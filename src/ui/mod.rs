//! Title, HUD, dialogue, pause, options, touch controls and credits. All text goes through `i18n::t`.
//!
//! Texts may name controls: `{jump}`, `{move}`, `{look}`... (see `icons::Icon::NAMES`) are drawn as the key,
//! button or touch icon of the device in use, e.g. `Press {grapple} to swing`.
//!
//! `update` runs the logic and `draw` only paints. The layout depends on the aspect ratio, which only `draw`
//! knows, so `draw` leaves it in `seen` for the next `update`.
use crate::{
    chapter::Chapter,
    game::Stats,
    gpu::Gpu,
    i18n::{self, Lang},
    input::{Bindings, TouchView},
    render::Renderer,
    types::*,
};
use std::cell::{Cell, RefCell};

mod atlas;
pub(crate) mod expeditions;
mod dialogue;
mod font;
pub(crate) mod home;
mod hud;
mod icons;
mod logo;
mod menu;
mod options;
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
pub use settings::{Placement, Run, Settings, StickView, TouchLayout, Video};

/// Whether that prompt asks for the button that uses things.
pub(crate) fn uses_things(prompt: &str) -> bool {
    hud::prompt_action(prompt) == crate::input::Action::Interact
}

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
    /// Kaia's clothes, in the house.
    Wardrobe,
    Credits,
    /// Which chapter to play.
    Levels,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum UiAction {
    NewGame,
    Home,
    Resume,
    /// Goes on with the saved run, from the title screen.
    Continue,
    /// Starts a chapter from its beginning, or goes on with the run it has.
    Play { chapter: Chapter, fresh: bool },
    ReturnMap,
    /// Puts the expedition that is going on away, safely, and departs for another one.
    Leave { chapter: Chapter, fresh: bool },
    /// Back to the last checkpoint of the run that is going on.
    RestartCheckpoint,
    /// The expedition from nothing. What she has found stays found.
    StartOver,
    QuitToTitle,
    Exit,
    Video(Video),
    Volume {
        music: f32,
        sfx: f32,
        voice: f32,
    },
    Sensitivity(f32),
    InvertY(bool),
    Language(Lang),
}
/// What the HUD shows. `prompt`, `objective` and the boss name are i18n keys.
#[derive(Clone, Debug, Default)]
pub struct Hud {
    pub cutaway: bool,
    pub air: Option<f32>,
    /// Metres remaining before she can breathe.
    pub depth: f32,
    pub can_release: bool,
    pub hp: f32,
    pub medkits: u32,
    pub arms: Arsenal,
    pub gems: u32,
    pub secrets: u32,
    pub secrets_total: u32,
    pub focus: f32,
    /// Remaining energy, winded, sprint engaged. Hidden at rest.
    pub stamina: Option<(f32, bool, bool)>,
    /// Cold below her clothes (above 0) or heat in them (below 0), and how much water weighs them down.
    pub strain: f32,
    pub damp: f32,
    pub slide_recharge: Option<f32>,
    /// How far the hook has recharged in a fight, 0..1, and whom it would bring over now, in virtual pixels.
    pub hook: Option<f32>,
    pub prey: Option<Vec2>,
    pub chain: u16,
    pub chain_time: f32,
    pub counter: f32,
    /// How close the finisher is, 0..1.
    pub earned: f32,
    /// A blockable attack in virtual pixels and seconds to contact.
    pub incoming: Option<(Vec2, f32)>,
    pub heat: f32,
    pub prompt: Option<&'static str>,
    pub objective: &'static str,
    /// Name, health 0..1 and phase, counted from 1.
    pub boss: Option<(&'static str, f32, u8)>,
    /// The plates of that boss.
    pub armour: Option<crate::enemies::tear::Armour>,
    /// Locked target in virtual pixels, and its health.
    pub lock: Option<(Vec2, f32)>,
    pub reticle: bool,
    /// How well Kaia is hidden, 0..1.
    pub cover: f32,
    /// Enemies know about her.
    pub fight: bool,
}

/// What the last `draw` was given.
#[derive(Clone, Debug, Default)]
struct View {
    /// `false` until there has been one.
    drawn: bool,
    hud: Hud,
    aspect: f32,
    touch: TouchView,
    device: Device,
}

pub struct Ui {
    atlas: atlas::Atlas,
    pub(crate) house: home::Overlay,
    returning: bool,
    starting_over: bool,
    pub chapter: Chapter,
    /// Seconds since the title card of the chapter came up.
    card: Option<f32>,
    pub screen: Screen,
    /// Control names shown by prompts; keep it equal to `InputState::bindings` if keys are ever rebound.
    pub bindings: Bindings,
    /// Point the grapple would catch now, in virtual pixels; set it every frame, `None` hides the marker.
    pub grapple_mark: Option<Vec2>,
    /// Set it when the relic is taken; without it the ending only counts collectables.
    pub stats: Option<Stats>,
    /// Refresh rate of the monitor.
    pub refresh: f32,
    phone: bool,
    settings: Settings,
    /// Settings are only stored for real players, never by tests or screenshots.
    persistent: bool,
    /// Actions for the next `update`: the stored settings at first, later changes made from outside of the menus.
    pending: Vec<UiAction>,
    fonts: font::Fonts,
    tex: TexId,
    time: f32,
    /// Screen that `age` and the menu refer to; differs from `screen` right after the game changes it.
    shown: Screen,
    age: f32,
    logo_age: f32,
    /// How long the player has let the wait for the checkpoint run.
    revive: f32,
    /// Where options, controls and credits go back to, and the row to select there.
    parent: (Screen, usize),
    menu: Menu,
    /// Open tab of the options, an index into `Self::sections`.
    section: usize,
    /// Turn in radians and pose of the model.
    fitting: (f32,u8),
    /// Where the pointer holds the model, and how fast it still spins.
    twirl: (Option<f32>,f32),
    /// The same for the controls.
    tab: usize,
    fps: hud::Fps,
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
        let height = gpu.size.1.max(gpu.tallest);
        let (fonts, atlas) = font::Fonts::new(height, gpu.device.limits().max_texture_dimension_2d);
        let tex = r.add_texture(gpu, &atlas);
        let settings = Settings {
            lang: i18n::current(),
            ..Default::default()
        };
        Self::build(fonts, tex, settings)
    }
    /// Takes over the options of a real player: they apply on the first frame, and changes are stored.
    pub fn adopt(&mut self, s: Settings) {
        self.settings = s;
        let s = &self.settings;
        self.pending = vec![
            UiAction::Language(s.lang),
            UiAction::Video(s.video),
            self.volume(),
            UiAction::Sensitivity(s.sensitivity),
            UiAction::InvertY(s.invert_y),
        ];
        self.persistent = true;
    }

    fn build(fonts: font::Fonts, tex: TexId, settings: Settings) -> Self {
        Self {
            chapter: Chapter::default(),
            card: None,
            atlas: Default::default(),
            house: Default::default(),
            returning: false,
            starting_over: false,
            screen: Screen::Title,
            bindings: Bindings::default(),
            grapple_mark: None,
            stats: None,
            refresh: 60.0,
            phone: cfg!(target_os = "android"),
            settings,
            persistent: false,
            pending: vec![],
            fonts,
            tex,
            time: 0.0,
            shown: Screen::Title,
            age: 0.0,
            logo_age: 0.0,
            revive: 0.0,
            parent: (Screen::Title, 0),
            menu: Menu::default(),
            section: 0,
            fitting: (0.,0),
            twirl: (None,0.),
            tab: 0,
            fps: hud::Fps::default(),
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
            if matches!(line, "say.harbour_page" | "say.harbour_sail") {
                self.dialogue.clear();
            }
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
    /// For pictures without tutorials.
    #[cfg(test)]
    pub fn hush(&mut self) {
        self.hints.clear();
    }
    /// She has just done what that hint is about.
    pub fn unhint(&mut self, line: &'static str) {
        for key in [line, dialogue::touch_hint(line)] {
            self.hints.retract(key);
        }
    }
    /// Kaia is speaking right now (lip sync).
    pub fn talking(&self) -> bool {
        self.dialogue.talking()
    }
    pub fn speech(&self) -> Option<(&str, f32)> {
        self.dialogue.speech()
    }
    /// Preview controls are local to the wardrobe. Only the clothing
    /// choice is part of the settings file.
    pub(crate) fn fitting(&self)->Option<(f32,u8,f32)> {
        (self.screen==Screen::Wardrobe)
            .then_some((self.fitting.0, self.fitting.1, if self.settings.reduced_motion {0.} else {self.time}))
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }
    /// The run that "Continue" on the title screen refers to; remembered between sessions.
    pub fn saved_run(&self) -> Option<&Run> {
        self.settings.run.as_ref()
    }
    /// The captain's weapon is hers from now on.
    pub fn keep_blunderbuss(&mut self, now: Run) {
        self.settings.blunderbuss = true;
        self.settings.put_run(now);
        self.save();
    }
    pub fn set_run(&mut self, run: Option<Run>) {
        if self.settings.run != run {
            match run {
                Some(run) => self.settings.put_run(run),
                None => self.settings.run = None,
            }
            self.save();
        }
    }
    pub fn run_of(&self, chapter: Chapter) -> Option<&Run> {
        self.settings.run_of(chapter)
    }
    /// Keeps the run of a chapter for whoever chooses it from the list.
    pub fn shelve(&mut self, run: Run) {
        self.settings.shelve(Some(run));
        self.save();
    }
    /// From outside of the menus: Alt+Enter, F11, the window manager.
    pub fn set_fullscreen(&mut self, on: bool) {
        self.settings.video.fullscreen = on;
        self.pending.push(UiAction::Video(self.settings.video));
        self.save();
    }
    /// Tells the real duration of a frame; the one in `update` has an upper limit.
    pub fn count_frame(&mut self, seconds: f32) {
        self.fps.update(seconds);
    }
    /// Tells what the time of a frame goes into, in milliseconds, see `Fps::explain`.
    pub fn count_work(&mut self, cpu: f32, gpu: Option<[f32; 3]>) {
        self.fps.explain(cpu, gpu);
    }
    /// The GPU ran out of memory: back to what the preset takes.
    pub fn forget_tuning(&mut self) {
        let v = &mut self.settings.video;
        v.set_quality(v.quality);
        self.pending.push(UiAction::Video(self.settings.video));
        self.save();
    }
    /// Remembers where the window is, for the next start.
    pub fn set_window(&mut self, window: Option<Placement>) {
        if self.settings.window != window {
            self.settings.window = window;
            self.save();
        }
    }
    /// A run is going on, even if a menu covers it.
    pub fn in_game(&self) -> bool {
        match self.screen {
            Screen::Title | Screen::Ending => false,
            Screen::Levels => self.map_over_run(),
            Screen::Options | Screen::Controls | Screen::Credits =>
                self.parent.0 == Screen::Pause || self.parent.0 == Screen::Levels && self.map_over_run(),
            _ => true,
        }
    }
    /// In the house, its atlas included.
    pub(crate) fn visiting(&self) -> bool {
        let root = if self.is_page(self.screen) && self.screen != Screen::Levels { self.parent.0 } else { self.screen };
        self.chapter == Chapter::Home && !matches!(root, Screen::Title | Screen::Ending)
    }
    /// Shows which chapter begins, over the dark.
    pub fn open_chapter(&mut self) {
        self.card = Some(0.0);
    }
    /// How dark the title card of a chapter keeps the picture, 0..1.
    pub fn curtain(&self) -> f32 {
        self.card.map_or(0.0, |t| 1.0 - theme::ramp(t, screens::CARD - 1.6, 1.6))
    }

    /// The 3D scene behind the current screen should keep moving: title and the pages opened from it.
    pub fn live_backdrop(&self) -> bool {
        match self.screen {
            Screen::Pause | Screen::Wardrobe | Screen::Levels | Screen::Ending => false,
            Screen::Options | Screen::Controls | Screen::Credits => self.parent.0 == Screen::Title,
            _ => true,
        }
    }

    pub fn update(&mut self, dt: f32, i: &Input, ev: &mut Vec<Event>) -> Vec<UiAction> {
        let mut out = std::mem::take(&mut self.pending);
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
            if view.drawn {
                self.hud.update(dt, &view.hud);
            }
            // Nobody speaks over a title card.
            if self.curtain() == 0.0 {
                self.dialogue.update(dt, ev);
            }
        }
        if self.screen == Screen::Play {
            if i.jump.pressed || i.confirm.pressed || i.interact.pressed {
                // Whoever has read it goes on at once.
                self.card = self.card.map(|t| if t > 0.6 { t.max(screens::CARD - 1.6) } else { t });
            }
            self.card = self.card.map(|t| t + dt).filter(|t| *t < screens::CARD);
            if self.curtain() == 0.0 {
                self.hints.update(dt);
            }
        }
        if i.map.pressed && self.screen == Screen::Pause && !self.returning && self.open_map() {
            ev.push(Event::Sfx(Sfx::UiAccept, Vec3::ZERO));
        } else if self.screen == Screen::Levels {
            self.atlas_input(i, &view, &mut out, ev);
        } else {
            if self.screen == Screen::Wardrobe {
                self.twirl(dt, i, &view);
            }
            for c in self.menu_commands(i, &view) {
                let before = (self.screen, self.returning, self.starting_over);
                self.run(c, &view, &mut out, ev);
                if before != (self.screen, self.returning, self.starting_over) { break }
            }
        }
        if self.screen == Screen::Dead {
            self.revive = if self.menu.selected == 0 { self.revive + dt } else { 0.0 };
            if self.revive > screens::REVIVE {
                self.start(UiAction::RestartCheckpoint, &mut out);
            }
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
            arms: view.hud.arms,
            opacity: self.settings.touch_opacity,
            stick: self.settings.stick,
            stick_known: self.settings.stick_known,
            slide_recharge: view.hud.slide_recharge,
            hook_recharge: view.hud.hook.filter(|k| *k < 1.0),
            prey: view.hud.prey.is_some(),
            sprint: view.hud.stamina.is_some_and(|(_, _, requested)| requested),
            parry: view.hud.incoming.is_some_and(|(_, t)| t <= crate::player::PARRY),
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
        if screen != Screen::Pause {
            self.house.panel = None;
        }
        if screen == Screen::Title {
            self.card = None;
        }
        if matches!(screen, Screen::Title | Screen::Dead) {
            self.dialogue.clear();
            self.hints.clear();
        }
        self.shown = screen;
        self.age = 0.0;
        self.revive = 0.0;
        self.menu.open();
    }
    fn on_options(&self) -> bool {
        self.screen == Screen::Options
    }
    fn is_page(&self, s: Screen) -> bool {
        matches!(s, Screen::Options | Screen::Controls | Screen::Credits | Screen::Levels)
    }

    // The first prologue has no way home yet. On a later visit to
    // Aethra the stamp belongs to this save just like any other trip.
    fn can_return_home(&self) -> bool {
        self.screen == Screen::Pause && self.chapter != Chapter::Home && self.settings.passport.unlocked()
    }

    /// The map waits for the first clear; from then on it is one press away, at home and on the road.
    fn can_open_map(&self) -> bool {
        matches!(self.screen, Screen::Play | Screen::Pause) && self.settings.passport.unlocked()
    }

    fn rows(&self, w: f32, h: f32) -> Vec<Row> {
        if self.screen == Screen::Pause && let Some(panel) = self.house.panel {
            return self.home_rows(panel,w,h);
        }
        let ctx = Context {
            can_continue: self.settings.run.is_some() || self.settings.passport.on_map,
            can_return_home: self.can_return_home(),
            can_open_map: self.can_open_map(),
            slots: !self.settings.other_slots.is_empty(),
            returning: self.returning,
            starting_over: self.starting_over,
            can_exit: !cfg!(target_os = "android"),
            touch: self.touched,
            phone: self.phone,
            section: self.sections()[self.section],
        };
        let mut rows=menu::rows(self.screen, &ctx, w, h);
        if self.settings.clothes.outfit != crate::character::Outfit::Winter {
            rows.retain(|row| row.item!=Item::Beanie);
        }
        rows
    }

    /// Drag the model with the mouse or a finger. The right stick turns it too,
    /// and the tab buttons by an eighth.
    fn twirl(&mut self, dt: f32, i: &Input, view: &View) {
        use std::f32::consts::{FRAC_PI_4, TAU};
        /// Radians per unit of the 720 lines: half a screen is most of a turn.
        const GRIP: f32 = 0.0105;
        let scale = paint::layout_scale(view.aspect);
        let card = menu::wardrobe_card(720.0 * view.aspect / scale, 720.0 / scale);
        let held = view.touch.pointer.filter(|(_, down)| *down).map(|(p, _)| p / scale);
        let (last, speed) = self.twirl;
        let mut turn = i.turn + i.page as f32 * FRAC_PI_4;
        self.twirl = match (held, last) {
            (Some(p), Some(x)) => {
                let step = (p.x - x) * GRIP;
                turn += step;
                // Follow the hand, without the noise of a single frame.
                (Some(p.x), speed + (step / dt.max(1e-3) - speed) * (dt * 18.0).min(1.0))
            }
            (Some(p), None) if !self.menu.holding() && !card.contains(p) => (Some(p.x), 0.0),
            _ => {
                let speed = if self.settings.reduced_motion || turn != 0.0 || speed.abs() < 0.02 { 0.0 } else { speed };
                turn += speed * dt;
                (None, speed * (-4.5 * dt).exp())
            }
        };
        self.fitting.0 = (self.fitting.0 + turn).rem_euclid(TAU);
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
        // While the model is held, the rows do not answer to the same pointer.
        let held = self.screen == Screen::Wardrobe && self.twirl.0.is_some();
        let pointer = view.touch.pointer.filter(|_| !held).map(|(p, down)| (p / scale, down));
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
            Command::Adjust(item,step) if self.house.panel.is_some() =>
                self.home_adjust(item,step,out).then_some(Sfx::UiMove),
            Command::Adjust(item, step) => self.adjust(item, step, out).then_some(Sfx::UiMove),
            Command::Set(item, at) => self.set(item, at, out).then_some(Sfx::UiMove),
            Command::Back => self.go_back(out).then_some(Sfx::UiBack),
        };
        ev.extend(sound.map(|s| Event::Sfx(s, Vec3::ZERO)));
    }

    fn activate(&mut self, item: Item, view: &View, out: &mut Vec<UiAction>) {
        match item {
            Item::Home if self.screen == Screen::Ending => self.start(UiAction::Home, out),
            Item::Levels => {
                self.open_map();
            }
            Item::NewGame => {
                self.stats = None;
                self.start(UiAction::NewGame, out);
            }
            // Between two expeditions she is at home.
            Item::Continue if self.settings.passport.on_map && self.settings.passport.unlocked() => self.start(UiAction::Home, out),
            Item::Continue => self.start(UiAction::Continue, out),
            Item::Slot => {
                self.settings.next_slot();
                self.menu.selected = 0;
                self.save();
            }
            Item::ReturnMap if self.can_return_home() => {
                self.returning = true;
                self.menu.open();
            }
            Item::SaveReturn if self.returning && self.can_return_home() => {
                self.returning = false;
                out.push(UiAction::ReturnMap);
            }
            Item::Restart => self.start(UiAction::RestartCheckpoint, out),
            Item::StartOver if self.can_return_home() => {
                self.starting_over = true;
                self.menu.open();
            }
            Item::SureStartOver if self.starting_over && self.can_return_home() => {
                self.starting_over = false;
                self.start(UiAction::StartOver, out);
            }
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
    pub(crate) fn open_wardrobe(&mut self) {
        self.fitting = (0., 0);
        self.twirl = (None, 0.);
        self.card = None;
        self.open_page(Screen::Wardrobe);
    }
    /// Puts the focus on a row of the menu that is open.
    fn select(&mut self, item: Item) {
        // Which rows there are does not depend on the size of the screen.
        self.menu.selected = self.rows(1280.0, 720.0).iter().position(|r| r.item == item).unwrap_or(0);
    }
    fn open_page(&mut self, page: Screen) {
        self.parent = (self.screen, self.menu.selected);
        self.screen = page;
        self.entered(page);
    }
    /// `false` when there is nowhere to go.
    fn go_back(&mut self, out: &mut Vec<UiAction>) -> bool {
        match self.screen {
            Screen::Pause if self.house.panel.is_some() => {
                self.house.panel = None;
                self.screen = Screen::Play;
                out.push(UiAction::Resume);
            }
            Screen::Pause if self.returning || self.starting_over => {
                let row = if self.returning { Item::ReturnMap } else { Item::StartOver };
                (self.returning, self.starting_over) = (false, false);
                self.menu.open();
                self.select(row);
            }
            Screen::Pause => {
                self.screen = Screen::Play;
                out.push(UiAction::Resume);
            }
            Screen::Wardrobe => {
                self.save();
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

    pub fn save(&self) {
        if self.persistent {
            self.settings.save();
        }
    }

    pub fn draw(&self, f: &mut UiFrame, aspect: f32, hud: &Hud, touch: &TouchView, device: Device) {
        let view = View {
            drawn: true,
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
        if self.settings.video.show_fps {
            self.fps.draw(&mut p, device, touch.layout);
        }
        p.finish();
        self.seen.replace(view);
        self.undrawn.set(0);
    }

    fn draw_play(&self, p: &mut Painter, view: &View, icons: &icons::IconSet) {
        if let Some(t) = self.card {
            return self.draw_card(p, t);
        }
        if view.hud.cutaway {
            let size = self.settings.subtitles.factor();
            self.dialogue.draw(p, icons, vec2(p.w * 0.5, p.h - 38.0), p.w.min(760. * size), size);
            return;
        }
        let layout = view.touch.layout;
        if self.chapter == Chapter::Home {
            self.draw_home_play(p,view,icons);
        } else if self.undrawn.get() > 4 {
            hud::HudState::settled(&view.hud, self.time).draw(p, &view.hud, icons, layout);
        } else if !self.hud.started {
            hud::HudState::starting(&view.hud).draw(p, &view.hud, icons, layout);
        } else {
            self.hud.draw(p, &view.hud, icons, layout);
        }
        if let Some(at) = self.grapple_mark {
            hud::draw_grapple_mark(p, at / p.scale(), 1.0, icons, self.time);
        }
        let touching = view.touch.active;
        if touching {
            let ctx = self.touch_context(view);
            touch::draw(p, &view.touch, &ctx, &self.glow, self.time);
        }
        // Thumbs cover the lower corners of a touch screen.
        let (from, to) = if touching {
            layout.free_span(p.w)
        } else {
            (0.0, p.w)
        };
        let size = self.settings.subtitles.factor();
        self.dialogue.draw(
            p,
            icons,
            vec2((from + to) * 0.5, p.h - 38.0),
            (to - from).min(760.0 * size),
            size,
        );
        // Below the boss bar, and on narrow screens also below the objective beside it.
        let top = match view.hud.boss {
            None => 44.0,
            Some(_) if p.w < 1200.0 => 236.0,
            // Its plates hang below the bar.
            Some(_) => if view.hud.armour.is_some() { 142.0 } else { 118.0 },
        };
        // Keep the tutorial between the objective and the pause/lamp buttons.
        let tired = view.hud.stamina.is_some_and(|(_, tired, _)| tired) && p.w >= 1280.0;
        let left = if top >= 236.0 { 0.0 } else { touch::safe_margin(p.w) + if tired { 426.0 } else { 350.0 } };
        let right = if touching { layout.top_span(p.w) - 8.0 } else { p.w };
        self.hints.draw(p, icons, top, (left, right), size);
    }
}

#[cfg(test)]
mod tests;
