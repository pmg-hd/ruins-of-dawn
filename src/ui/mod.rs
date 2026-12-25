//! Title, HUD, dialogue, pause, options, touch controls and credits. All text goes through `i18n::t`.
//!
//! Texts may name controls: `{jump}`, `{move}`, `{look}`... (see `icons::Icon::NAMES`) are drawn as the key,
//! button or touch icon of the device in use, e.g. `Press {grapple} to swing`.
//!
//! `update` runs the logic and `draw` only paints. The layout depends on the aspect ratio, which only `draw`
//! knows, so `draw` leaves it in `seen` for the next `update`.
use crate::{
    game::Stats,
    gpu::Gpu,
    i18n::{self, Lang, t, tf},
    input::{Bindings, TouchView},
    render::{Quality, Renderer},
    types::*,
};
use std::cell::{Cell, RefCell};

mod dialogue;
mod font;
mod hud;
mod icons;
mod logo;
mod menu;
mod paint;
#[cfg(test)]
mod preview;
mod screens;
mod settings;
mod text;
mod theme;
pub mod thumbs;
pub mod touch;

use menu::{Command, Context, Item, Menu, Row};
use paint::Painter;
pub use settings::{Run, Settings, StickView, TouchLayout};

/// Hidden secrets in the level.
pub const SECRETS_TOTAL: u32 = 5;
/// Phases of the boss fight, one diamond each under its bar.
pub const BOSS_PHASES: u8 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Screen {
    #[default]
    Title,
    Play,
    Pause,
    Options,
    Controls,
    Dead,
    Ending,
    Credits,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum UiAction {
    NewGame,
    Resume,
    /// Also sent by "Continue" on the title screen.
    RestartCheckpoint,
    QuitToTitle,
    Exit,
    Quality(Quality),
    Volume {
        music: f32,
        sfx: f32,
    },
    Sensitivity(f32),
    InvertY(bool),
    Language(Lang),
}
/// What the HUD shows. `prompt`, `objective` and the boss name are i18n keys.
#[derive(Clone, Debug, Default)]
pub struct Hud {
    pub hp: f32,
    pub medkits: u32,
    pub gems: u32,
    pub secrets: u32,
    pub focus: f32,
    pub heat: f32,
    pub prompt: Option<&'static str>,
    pub objective: &'static str,
    /// Name, health 0..1 and phase, counted from 1.
    pub boss: Option<(&'static str, f32, u8)>,
    /// Locked target in virtual pixels, and its health.
    pub lock: Option<(Vec2, f32)>,
    pub reticle: bool,
    /// How well Kaia is hidden, 0..1.
    pub cover: f32,
    pub fps: f32,
}

/// What the last `draw` was given.
#[derive(Clone, Debug, Default)]
struct View {
    hud: Hud,
    aspect: f32,
    touch: TouchView,
    device: Device,
}

pub struct Ui {
    pub screen: Screen,
    /// Control names shown by prompts; keep it equal to `InputState::bindings` if keys are ever rebound.
    pub bindings: Bindings,
    /// Point the grapple would catch now, in virtual pixels; set it every frame, `None` hides the marker.
    pub grapple_mark: Option<Vec2>,
    /// Set it when the relic is taken; without it the ending only counts collectables.
    pub stats: Option<Stats>,
    settings: Settings,
    /// Settings are only stored for real players, never by tests or screenshots.
    persistent: bool,
    /// Actions that apply the stored settings on the first frame.
    startup: Vec<UiAction>,
    fonts: font::Fonts,
    tex: TexId,
    time: f32,
    /// Screen that `age` and the menu refer to; differs from `screen` right after the game changes it.
    shown: Screen,
    age: f32,
    logo_age: f32,
    /// Where options, controls and credits go back to, and the row to select there.
    parent: (Screen, usize),
    menu: Menu,
    tab: usize,
    hud: hud::HudState,
    dialogue: dialogue::Dialogue,
    hints: dialogue::Hints,
    glow: touch::Glow,
    /// Fingers have been used: the options for them appear.
    touched: bool,
    /// Seconds that the thumb has moved Kaia, until the stick is known.
    steered: f32,
    seen: RefCell<View>,
    /// Updates since the last `draw`; more than a few mean that `seen` is out of date (screenshots).
    undrawn: Cell<u32>,
}

impl Default for Ui {
    /// Interface without a GPU, for tests.
    fn default() -> Self {
        Self::build(
            font::Fonts::new(720, 4096).0,
            TexId::default(),
            Settings::default(),
        )
    }
}

impl Ui {
    pub fn new(gpu: &Gpu, r: &mut Renderer) -> Self {
        let (fonts, atlas) =
            font::Fonts::new(gpu.size.1, gpu.device.limits().max_texture_dimension_2d);
        let tex = r.add_texture(gpu, &atlas);
        let launch = Settings {
            lang: i18n::current(),
            quality: r.quality,
            ..Default::default()
        };
        let mut ui = Self::build(fonts, tex, launch.clone());
        ui.persistent = gpu.surface.is_some();
        if ui.persistent && ui.settings.load() {
            // A language forced on the command line wins over the stored one.
            if i18n::detect() != launch.lang {
                ui.settings.lang = launch.lang;
            }
            let s = &ui.settings;
            ui.startup = vec![
                UiAction::Language(s.lang),
                UiAction::Quality(s.quality),
                UiAction::Sensitivity(s.sensitivity),
                UiAction::InvertY(s.invert_y),
            ];
        }
        ui
    }

    fn build(fonts: font::Fonts, tex: TexId, settings: Settings) -> Self {
        Self {
            screen: Screen::Title,
            bindings: Bindings::default(),
            grapple_mark: None,
            stats: None,
            settings,
            persistent: false,
            startup: vec![],
            fonts,
            tex,
            time: 0.0,
            shown: Screen::Title,
            age: 0.0,
            logo_age: 0.0,
            parent: (Screen::Title, 0),
            menu: Menu::default(),
            tab: 0,
            hud: hud::HudState::default(),
            dialogue: dialogue::Dialogue::default(),
            hints: dialogue::Hints::default(),
            glow: touch::Glow::default(),
            touched: cfg!(target_os = "android"),
            steered: 0.0,
            seen: RefCell::new(View {
                aspect: 16.0 / 9.0,
                ..Default::default()
            }),
            undrawn: Cell::new(0),
        }
    }

    /// Queues a subtitle. `line` is an i18n key; `say.colossus.*` and `say.voice.*` change the speaker.
    pub fn say(&mut self, line: &'static str) {
        if self.screen != Screen::Title {
            self.dialogue.say(line);
        }
    }
    /// Queues a tutorial hint. `line` is an i18n key.
    pub fn hint(&mut self, line: &'static str) {
        if self.screen != Screen::Title {
            let few = self.minimal(&self.seen.borrow());
            self.hints.show(if few {
                dialogue::touch_hint(line)
            } else {
                line
            });
        }
    }
    /// Kaia is speaking right now (lip sync).
    pub fn talking(&self) -> bool {
        self.dialogue.talking()
    }
    pub fn settings(&self) -> &Settings {
        &self.settings
    }
    /// The run that "Continue" on the title screen refers to; remembered between sessions.
    pub fn saved_run(&self) -> Option<&Run> {
        self.settings.run.as_ref()
    }
    pub fn set_run(&mut self, run: Option<Run>) {
        if self.settings.run != run {
            self.settings.run = run;
            self.save();
        }
    }
    /// A run is going on, even if a menu covers it.
    pub fn in_game(&self) -> bool {
        match self.screen {
            Screen::Title | Screen::Ending => false,
            Screen::Options | Screen::Controls | Screen::Credits => self.parent.0 != Screen::Title,
            _ => true,
        }
    }
    /// The 3D scene behind the current screen should keep moving: title and the pages opened from it.
    pub fn live_backdrop(&self) -> bool {
        match self.screen {
            Screen::Pause => false,
            Screen::Options | Screen::Controls | Screen::Credits => self.parent.0 == Screen::Title,
            _ => true,
        }
    }

    pub fn update(&mut self, dt: f32, i: &Input, ev: &mut Vec<Event>) -> Vec<UiAction> {
        let mut out = std::mem::take(&mut self.startup);
        if self.time == 0.0 {
            out.push(self.volume());
        }
        self.time += dt;
        self.undrawn.set(self.undrawn.get().saturating_add(1));
        if self.shown != self.screen {
            self.entered(self.screen);
        }
        self.age += dt;
        self.logo_age += dt;
        self.menu.animate(dt);
        let view = self.seen.get_mut().clone();
        self.touched |= view.touch.active;
        if self.screen == Screen::Play && view.touch.active {
            self.learn_stick(dt, &view.touch);
            self.glow_buttons(dt, &view);
        }
        if matches!(self.screen, Screen::Play | Screen::Ending) {
            self.hud.update(dt, &view.hud);
            self.dialogue.update(dt, ev);
        }
        if self.screen == Screen::Play {
            self.hints.update(dt);
        }
        for c in self.menu_commands(i, &view) {
            self.run(c, &view, &mut out, ev);
        }
        out
    }

    /// Only the useful touch buttons are on screen.
    fn minimal(&self, view: &View) -> bool {
        view.touch.active && self.settings.touch == TouchLayout::Minimal
    }
    /// Stops showing where the stick is once the player has walked with it.
    fn learn_stick(&mut self, dt: f32, view: &TouchView) {
        let pushed = view
            .stick
            .is_some_and(|(c, thumb)| c.distance(thumb) > touch::STICK_RADIUS * 0.2);
        if !pushed || self.settings.stick_known {
            return;
        }
        self.steered += dt;
        if self.steered > 1.0 {
            self.settings.stick_known = true;
            self.save();
        }
    }
    fn glow_buttons(&mut self, dt: f32, view: &View) {
        let prompt = self.touch_context(view).prompt;
        self.glow
            .update(dt, &view.touch, prompt, |a| self.hints.names(a));
    }
    fn touch_context(&self, view: &View) -> touch::Context {
        touch::Context {
            prompt: view.hud.prompt.map(if self.minimal(view) {
                hud::thumb_action
            } else {
                hud::prompt_action
            }),
            medkits: view.hud.medkits,
            stick: self.settings.stick,
            stick_known: self.settings.stick_known,
        }
    }

    /// Reacts to a screen change, made here or by the game.
    fn entered(&mut self, screen: Screen) {
        let resumed = screen == Screen::Play && matches!(self.shown, Screen::Pause);
        if resumed {
            self.hud.remind_objective();
        }
        let back_to_title = screen == Screen::Title && !self.is_page(self.shown);
        if back_to_title {
            self.logo_age = 0.0;
        }
        if matches!(screen, Screen::Title | Screen::Dead) {
            self.dialogue.clear();
            self.hints.clear();
        }
        self.shown = screen;
        self.age = 0.0;
        self.menu.open();
    }
    fn is_page(&self, s: Screen) -> bool {
        matches!(s, Screen::Options | Screen::Controls | Screen::Credits)
    }

    fn rows(&self, w: f32, h: f32) -> Vec<Row> {
        let ctx = Context {
            can_continue: self.settings.run.is_some(),
            can_exit: !cfg!(target_os = "android"),
            touch: self.touched,
        };
        menu::rows(self.screen, &ctx, w, h)
    }

    fn menu_commands(&mut self, i: &Input, view: &View) -> Vec<Command> {
        let ready = match self.screen {
            Screen::Ending => self.age > screens::ENDING_DELAY,
            Screen::Dead => self.age > screens::DEAD_DELAY,
            _ => true,
        };
        if !ready {
            return vec![];
        }
        let scale = paint::layout_scale(view.aspect);
        let rows = self.rows(720.0 * view.aspect / scale, 720.0 / scale);
        let pointer = view.touch.pointer.map(|(p, down)| (p / scale, down));
        self.menu.input(&rows, i, pointer)
    }

    fn run(&mut self, c: Command, view: &View, out: &mut Vec<UiAction>, ev: &mut Vec<Event>) {
        let sound = match c {
            Command::Moved => Some(Sfx::UiMove),
            Command::Activate(item) => {
                self.activate(item, view, out);
                Some(if item == Item::Back {
                    Sfx::UiBack
                } else {
                    Sfx::UiAccept
                })
            }
            Command::Adjust(item, step) => self.adjust(item, step, out).then_some(Sfx::UiMove),
            Command::Set(item, at) => self.set(item, at, out).then_some(Sfx::UiMove),
            Command::Back => self.go_back(out).then_some(Sfx::UiBack),
        };
        ev.extend(sound.map(|s| Event::Sfx(s, Vec3::ZERO)));
    }

    fn activate(&mut self, item: Item, view: &View, out: &mut Vec<UiAction>) {
        match item {
            Item::NewGame => {
                self.stats = None;
                self.start(UiAction::NewGame, out);
            }
            Item::Continue | Item::Restart => self.start(UiAction::RestartCheckpoint, out),
            Item::Resume => {
                self.screen = Screen::Play;
                out.push(UiAction::Resume);
            }
            Item::Options => self.open_page(Screen::Options),
            Item::Controls => {
                self.tab = screens::TABS
                    .iter()
                    .position(|(d, _)| *d == view.device)
                    .unwrap_or(0);
                self.open_page(Screen::Controls);
            }
            Item::Credits => self.open_page(Screen::Credits),
            Item::QuitToTitle => {
                self.screen = Screen::Title;
                out.push(UiAction::QuitToTitle);
            }
            Item::Exit => out.push(UiAction::Exit),
            Item::Back => {
                self.go_back(out);
            }
            _ => {}
        }
    }
    /// Leaves the menus for a fresh run from some checkpoint.
    fn start(&mut self, action: UiAction, out: &mut Vec<UiAction>) {
        self.dialogue.clear();
        self.hints.clear();
        self.hud = hud::HudState::default();
        self.screen = Screen::Play;
        out.push(action);
    }
    fn open_page(&mut self, page: Screen) {
        self.parent = (self.screen, self.menu.selected);
        self.screen = page;
        self.entered(page);
    }
    /// `false` when there is nowhere to go.
    fn go_back(&mut self, out: &mut Vec<UiAction>) -> bool {
        match self.screen {
            Screen::Pause => {
                self.screen = Screen::Play;
                out.push(UiAction::Resume);
            }
            Screen::Options | Screen::Controls | Screen::Credits => {
                self.save();
                let (screen, row) = self.parent;
                self.screen = screen;
                self.entered(screen);
                self.menu.selected = row;
            }
            _ => return false,
        }
        true
    }

    fn volume(&self) -> UiAction {
        UiAction::Volume {
            music: self.settings.music,
            sfx: self.settings.sfx,
        }
    }
    /// Emits the action that applies the current value of an option.
    fn apply(&self, item: Item, out: &mut Vec<UiAction>) {
        let s = &self.settings;
        out.extend(match item {
            Item::Language => Some(UiAction::Language(s.lang)),
            Item::Quality => Some(UiAction::Quality(s.quality)),
            Item::Music | Item::Effects => Some(self.volume()),
            Item::Sensitivity => Some(UiAction::Sensitivity(s.sensitivity)),
            Item::InvertY => Some(UiAction::InvertY(s.invert_y)),
            _ => None,
        });
    }
    /// `false` when the value was already at its limit.
    fn adjust(&mut self, item: Item, step: i32, out: &mut Vec<UiAction>) -> bool {
        const QUALITIES: [Quality; 3] = [Quality::Low, Quality::Medium, Quality::High];
        let before = (self.settings.clone(), self.tab);
        let s = &mut self.settings;
        match item {
            Item::Language => s.lang = cycle(&Lang::ALL, s.lang, step),
            Item::Quality => s.quality = cycle(&QUALITIES, s.quality, step),
            Item::InvertY => s.invert_y = !s.invert_y,
            Item::TouchButtons => {
                s.touch = cycle(&[TouchLayout::Minimal, TouchLayout::Full], s.touch, step)
            }
            Item::Stick => {
                const VIEWS: [StickView; 3] =
                    [StickView::Hidden, StickView::WhenTouched, StickView::Always];
                s.stick = cycle(&VIEWS, s.stick, step)
            }
            Item::Tabs => {
                self.tab = (self.tab as i32 + step).rem_euclid(screens::TABS.len() as i32) as usize
            }
            Item::Music | Item::Effects => {
                return self.set(item, self.fraction(item) + step as f32 * 0.05, out);
            }
            Item::Sensitivity => {
                let (min, max) = settings::SENSITIVITY;
                return self.set(
                    item,
                    self.fraction(item) + step as f32 * 0.1 / (max - min),
                    out,
                );
            }
            _ => {}
        }
        self.apply(item, out);
        before != (self.settings.clone(), self.tab)
    }
    /// Moves a slider or picks a tab by position. Values snap to round numbers.
    fn set(&mut self, item: Item, at: f32, out: &mut Vec<UiAction>) -> bool {
        let before = (self.settings.clone(), self.tab);
        let at = at.clamp(0.0, 1.0);
        let percent = (at * 20.0).round() / 20.0;
        let (min, max) = settings::SENSITIVITY;
        match item {
            Item::Music => self.settings.music = percent,
            Item::Effects => self.settings.sfx = percent,
            Item::Sensitivity => {
                self.settings.sensitivity = ((min + at * (max - min)) * 10.0).round() / 10.0
            }
            Item::Tabs => {
                self.tab = ((at * screens::TABS.len() as f32) as usize).min(screens::TABS.len() - 1)
            }
            _ => {}
        }
        let changed = before != (self.settings.clone(), self.tab);
        if changed {
            self.apply(item, out);
        }
        changed
    }
    fn fraction(&self, item: Item) -> f32 {
        let (min, max) = settings::SENSITIVITY;
        match item {
            Item::Music => self.settings.music,
            Item::Effects => self.settings.sfx,
            Item::Sensitivity => (self.settings.sensitivity - min) / (max - min),
            _ => 0.0,
        }
    }
    fn value_text(&self, item: Item) -> String {
        let s = &self.settings;
        let percent = |v: f32| tf("ui.percent", &[("n", &format!("{:.0}", v * 100.0))]);
        match item {
            Item::Language => s.lang.native_name().into(),
            Item::Quality => t(match s.quality {
                Quality::Low => "ui.quality.low",
                Quality::Medium => "ui.quality.medium",
                Quality::High => "ui.quality.high",
            })
            .into(),
            Item::Music => percent(s.music),
            Item::Effects => percent(s.sfx),
            Item::Sensitivity => format!("{:.1}", s.sensitivity),
            Item::InvertY => t(if s.invert_y { "ui.on" } else { "ui.off" }).into(),
            Item::TouchButtons => t(match s.touch {
                TouchLayout::Minimal => "ui.touch.minimal",
                TouchLayout::Full => "ui.touch.full",
            })
            .into(),
            Item::Stick => t(match s.stick {
                StickView::Hidden => "ui.stick.hidden",
                StickView::WhenTouched => "ui.stick.touched",
                StickView::Always => "ui.stick.always",
            })
            .into(),
            _ => String::new(),
        }
    }
    fn save(&self) {
        if self.persistent {
            self.settings.save();
        }
    }

    pub fn draw(&self, f: &mut UiFrame, aspect: f32, hud: &Hud, touch: &TouchView, device: Device) {
        let view = View {
            hud: hud.clone(),
            aspect,
            touch: touch.clone(),
            device,
        };
        let icons = icons::IconSet {
            bindings: &self.bindings,
            device,
            pad: touch.pad,
            minimal: device == Device::Touch && self.minimal(&view),
        };
        let mut p = Painter::new(f, &self.fonts, self.tex, aspect, touch.height_px);
        match self.screen {
            Screen::Play => self.draw_play(&mut p, &view, &icons),
            _ => self.draw_screen(&mut p, &view, &icons),
        }
        p.finish();
        self.seen.replace(view);
        self.undrawn.set(0);
    }

    fn draw_play(&self, p: &mut Painter, view: &View, icons: &icons::IconSet) {
        if self.undrawn.get() > 4 {
            hud::HudState::settled(&view.hud, self.time).draw(p, &view.hud, icons);
        } else {
            self.hud.draw(p, &view.hud, icons);
        }
        if let Some(at) = self.grapple_mark {
            hud::draw_grapple_mark(p, at / p.scale(), icons, self.time);
        }
        let touching = view.touch.active;
        if touching {
            let ctx = self.touch_context(view);
            touch::draw(p, &view.touch, &ctx, &self.glow, self.time);
        }
        // Thumbs cover the lower corners of a touch screen.
        let (from, to) = if touching {
            touch::free_span(p.w, view.touch.full)
        } else {
            (0.0, p.w)
        };
        self.dialogue.draw(
            p,
            icons,
            vec2((from + to) * 0.5, p.h - 38.0),
            (to - from).min(760.0),
        );
        let center = p.w * 0.5;
        // Below the boss bar, and on narrow screens also below the objective beside it.
        let top = match view.hud.boss {
            None => 44.0,
            Some(_) if p.w < 1200.0 => 236.0,
            Some(_) => 118.0,
        };
        self.hints.draw(
            p,
            icons,
            vec2(center, top),
            (p.w - 540.0).clamp(420.0, 760.0),
        );
    }
}

fn cycle<T: PartialEq + Copy>(all: &[T], now: T, step: i32) -> T {
    let i = all.iter().position(|v| *v == now).unwrap_or(0) as i32;
    all[(i + step).rem_euclid(all.len() as i32) as usize]
}

#[cfg(test)]
mod tests;
