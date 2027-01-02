//! Behaviour of the whole interface, driven the way the game drives it.
use super::{menu::Section, *};
use crate::{i18n::t, render::Quality};
use std::sync::{Mutex, MutexGuard};

/// The language is global: tests that change it or measure text take turns.
static LANGUAGE: Mutex<()> = Mutex::new(());
fn in_language(l: Lang) -> MutexGuard<'static, ()> {
    let guard = LANGUAGE.lock().unwrap_or_else(|e| e.into_inner());
    i18n::set(l);
    guard
}

const DT: f32 = 1.0 / 60.0;
fn press() -> Btn {
    Btn {
        held: true,
        pressed: true,
        released: false,
    }
}
fn confirm() -> Input {
    Input {
        confirm: press(),
        ..Default::default()
    }
}
fn back() -> Input {
    Input {
        back: press(),
        pause: press(),
        ..Default::default()
    }
}
fn map() -> Input {
    Input {
        map: press(),
        ..Default::default()
    }
}
fn nav(x: f32, y: f32) -> Input {
    Input {
        nav: vec2(x, y),
        ..Default::default()
    }
}

struct Bench {
    ui: Ui,
    aspect: f32,
    touch: TouchView,
    hud: Hud,
}
impl Bench {
    fn new(screen: Screen) -> Self {
        let mut ui = Ui::default();
        ui.screen = screen;
        Self {
            ui,
            aspect: 16.0 / 9.0,
            touch: TouchView::default(),
            hud: Hud {
                hp: 1.0,
                ..Default::default()
            },
        }
    }
    fn draw(&mut self) -> UiFrame {
        let mut f = UiFrame::default();
        self.ui.draw(
            &mut f,
            self.aspect,
            &self.hud,
            &self.touch,
            Device::KeyboardMouse,
        );
        f
    }
    /// One frame like `Game::update`: the actions that change the screen are applied here.
    fn step(&mut self, i: &Input) -> Vec<UiAction> {
        let out = self.ui.update(DT, i, &mut vec![]);
        self.draw();
        out
    }
    fn wait(&mut self, seconds: f32) {
        for _ in 0..(seconds / DT) as u32 {
            self.step(&Input::default());
        }
    }
    /// `wait` in coarse steps, for tests that visit many screens.
    fn skip(&mut self, seconds: f32) {
        for _ in 0..(seconds * 10.0) as u32 {
            self.ui.update(0.1, &Input::default(), &mut vec![]);
            self.draw();
        }
    }
    fn select(&mut self, item: Item) {
        let rows = self.ui.rows(720.0 * self.aspect, 720.0);
        self.ui.menu.selected = rows
            .iter()
            .position(|r| r.item == item)
            .unwrap_or_else(|| panic!("no {item:?} here"));
    }
    /// Opens the options at the tab with that row and selects it.
    fn option(&mut self, item: Item) {
        for section in 0..self.ui.sections().len() {
            self.ui.section = section;
            if self.items().contains(&item) {
                return self.select(item);
            }
        }
        panic!("no {item:?} here");
    }
    fn items(&self) -> Vec<Item> {
        let rows = self.ui.rows(720.0 * self.aspect, 720.0);
        rows.iter().map(|r| r.item).collect()
    }
    fn choose(&mut self, item: Item) -> Vec<UiAction> {
        self.select(item);
        self.step(&confirm())
    }
    fn click(&mut self, item: Item) -> Vec<UiAction> {
        let rows = self.ui.rows(720.0 * self.aspect, 720.0);
        let at = rows
            .iter()
            .find(|r| r.item == item)
            .map(|r| r.rect.center())
            .unwrap_or_default();
        let mut out = vec![];
        for down in [true, false] {
            self.touch.pointer = Some((at, down));
            self.draw();
            out.extend(self.step(&Input::default()));
        }
        out
    }
}

#[test]
fn title_starts_a_game_with_every_device() {
    let mut b = Bench::new(Screen::Title);
    b.wait(0.1);
    assert_eq!(b.step(&confirm()), [UiAction::NewGame]);
    assert_eq!(b.ui.screen, Screen::Play);
    let mut b = Bench::new(Screen::Title);
    b.wait(0.1);
    assert_eq!(b.click(Item::NewGame), [UiAction::NewGame]);
}

#[test]
fn home_bookmarks_and_labels_work_with_fingers_and_keys() {
    use super::home::Panel;
    let mut b = Bench::new(Screen::Title);
    b.wait(0.1);
    b.touch.active = true;
    assert!(!b.items().contains(&Item::Home), "the house opens after the prologue");
    b.ui.settings.passport.entries.entry(Chapter::Prologue).or_default().stamp = Some(String::new());
    assert!(!b.items().contains(&Item::Home), "the house belongs to the selected save");
    b.ui.settings.passport.on_map = true;
    assert_eq!(b.click(Item::Continue), [UiAction::Home]);
    b.ui.settings.passport = Default::default();
    b.ui.chapter = Chapter::Home;
    b.ui.visit_panel(Panel::Sill(0));
    assert_eq!(b.items(), [Item::Browse, Item::Back]);
    assert_eq!(b.click(Item::Back), [UiAction::Resume]);
    assert_eq!(b.ui.house.panel, None);
    let run = Run { checkpoint: 4, taken: vec![22, 69], ..Default::default() };
    b.ui.set_run(Some(run.clone()));
    b.ui.visit_panel(Panel::Book);
    b.choose(Item::Browse);
    assert_eq!(b.ui.settings().home.bookmark, 1);
    for lang in [Lang::Es, Lang::Es419, Lang::En] {
        assert_eq!(b.choose(Item::Language), [UiAction::Language(lang)]);
        assert_eq!(b.ui.house.panel, Some(Panel::Book));
        assert_eq!(b.ui.settings().home.bookmark, 1);
    }
    assert_eq!(b.step(&back()), [UiAction::Resume]);
    b.ui.visit_panel(Panel::Book);
    assert_eq!(b.ui.settings().home.bookmark, 1);
    b.click(Item::Browse);
    assert_eq!(b.ui.settings().home.bookmark, 0);
    b.step(&back());
    b.ui.visit_panel(Panel::Case(0));
    assert!(!b.items().contains(&Item::TurnPiece));
    b.ui.settings.passport.entries.entry(Chapter::Prologue).or_default().stamp = Some("2026-12-31".into());
    b.choose(Item::TurnPiece);
    assert_eq!(b.ui.house.turn, 1);
    b.choose(Item::Browse);
    assert_eq!(b.ui.house.turn, 0);
    assert!(!b.items().contains(&Item::TurnPiece));
    // The key of the map works over an exhibit too, and closes beside it.
    assert!(b.step(&map()).is_empty());
    assert_eq!((b.ui.screen, b.ui.house.panel), (Screen::Levels, None));
    assert_eq!(b.step(&map()), [UiAction::Resume]);
    assert_eq!(b.ui.screen, Screen::Play);
    assert_eq!(b.ui.saved_run(), Some(&run));
}

/// Nothing stands between "where to?" and the paper itself.
#[test]
fn the_map_opens_in_one_step_and_closes_where_it_was_opened() {
    let mut b = Bench::new(Screen::Play);
    b.wait(0.1);
    b.ui.chapter = Chapter::Home;
    assert!(!b.ui.open_map(), "locked until the first clear");
    b.ui.screen = Screen::Pause;
    assert!(!b.items().contains(&Item::Levels) && b.step(&map()).is_empty());
    assert_eq!(b.ui.screen, Screen::Pause);
    b.ui.settings.passport.entries.entry(Chapter::Prologue).or_default().stamp = Some(String::new());
    b.ui.settings.passport.focus = "05".into();
    for chapter in [Chapter::Home, Chapter::Court] {
        b.ui.chapter = chapter;
        let before = b.ui.settings.clone();
        // At the table, or with the key while playing.
        b.ui.screen = Screen::Play;
        assert!(b.ui.open_map());
        assert_eq!((b.ui.screen, b.ui.settings.passport.focus.as_str()), (Screen::Levels, "05"));
        assert_eq!(b.step(&back()), [UiAction::Resume]);
        assert_eq!(b.ui.screen, Screen::Play);
        // From the pause menu: its row, the key and a finger.
        b.ui.screen = Screen::Pause;
        b.wait(0.1);
        assert!(b.choose(Item::Levels).is_empty());
        assert_eq!(b.ui.screen, Screen::Levels);
        assert_eq!(b.ui.in_game(), chapter != Chapter::Home);
        assert!(b.step(&back()).is_empty());
        assert_eq!(b.ui.screen, Screen::Pause);
        assert_eq!(b.items()[b.ui.menu.selected], Item::Levels, "the row stays selected");
        b.step(&map());
        assert_eq!(b.ui.screen, Screen::Levels);
        b.step(&map());
        assert_eq!(b.ui.screen, Screen::Pause);
        b.click(Item::Levels);
        assert_eq!(b.ui.screen, Screen::Levels);
        // A page opened from the map comes back to it, and the expedition is still there.
        b.ui.open_page(Screen::Options);
        assert_eq!(b.ui.in_game(), chapter != Chapter::Home);
        b.step(&back());
        b.step(&back());
        b.touch.pointer = None;
        assert_eq!(b.ui.screen, Screen::Pause);
        assert_eq!(b.ui.settings, before);
    }
}

#[test]
fn continue_appears_with_a_checkpoint() {
    let mut b = Bench::new(Screen::Title);
    let has = |b: &Bench| {
        b.ui.rows(1280.0, 720.0)
            .iter()
            .any(|r| r.item == Item::Continue)
    };
    assert!(!has(&b));
    b.ui.set_run(Some(Run {
        checkpoint: 3,
        ..Default::default()
    }));
    assert!(has(&b));
    assert!(
        b.choose(Item::Continue)
            .contains(&UiAction::Continue)
    );
}

#[test]
fn the_house_is_part_of_a_save_and_not_a_title_shortcut() {
    let mut b = Bench::new(Screen::Pause);
    b.wait(0.1);
    b.ui.chapter = Chapter::Prologue;
    assert!(!b.items().contains(&Item::ReturnMap));
    b.ui.settings.passport.entries.entry(Chapter::Prologue).or_default().stamp = Some(String::new());
    for c in Chapter::ALL {
        b.ui.chapter = c;
        assert!(b.items().contains(&Item::ReturnMap), "{c:?}");
        let before = b.ui.settings.clone();
        assert!(b.choose(Item::ReturnMap).is_empty());
        assert_eq!(b.items(), [Item::Back, Item::SaveReturn]);
        assert!(b.step(&back()).is_empty());
        assert_eq!(b.ui.settings, before);
        assert_eq!(b.ui.screen, Screen::Pause);
        assert!(!b.ui.returning);
        assert_eq!(b.items().contains(&Item::StartOver), c != Chapter::Home);
        if c == Chapter::Home { continue }
        assert!(b.choose(Item::StartOver).is_empty());
        assert_eq!(b.items(), [Item::Back, Item::SureStartOver]);
        b.step(&back());
        assert!(b.ui.screen == Screen::Pause && !b.ui.starting_over);
        b.choose(Item::StartOver);
        assert_eq!(b.choose(Item::SureStartOver), [UiAction::StartOver]);
        b.ui.screen = Screen::Pause;
    }
    b.touch.active = true;
    b.ui.chapter = Chapter::Court;
    assert!(b.click(Item::ReturnMap).is_empty());
    assert_eq!(b.click(Item::SaveReturn), [UiAction::ReturnMap]);
    b.ui.chapter = Chapter::Home;
    assert!(!b.items().contains(&Item::ReturnMap));
    b.ui.screen = Screen::Title;
    assert!(!b.items().contains(&Item::Home));
    b.ui.settings.new_slot();
    b.ui.chapter = Chapter::Prologue;
    b.ui.screen = Screen::Pause;
    assert!(!b.items().contains(&Item::ReturnMap));
}

#[test]
fn reduced_motion_holds_the_entire_desk_still() {
    let _lang = in_language(Lang::Es);
    let mut b = Bench::new(Screen::Title);
    b.ui.return_to_map(Run::default(), true);
    let frame = |b: &mut Bench, t| {
        b.ui.time = t;
        let f = b.draw();
        assert_eq!(f.batches.len(), 1);
        f.verts.into_iter().map(|v| (v.pos, v.uv, v.color)).collect::<Vec<_>>()
    };
    assert!(frame(&mut b, 0.25) != frame(&mut b, 2.75));
    b.ui.settings.reduced_motion = true;
    let still = frame(&mut b, 0.25);
    assert!(still == frame(&mut b, 2.75), "motion remained in the illustrated atlas");
}

#[test]
fn atlas_requires_a_clear_and_an_explicit_departure() {
    let mut b = Bench::new(Screen::Title);
    b.ui.set_run(Some(Run { checkpoint: 10, ..Default::default() }));
    assert!(!b.items().contains(&Item::Levels));
    b.ui.show_map();
    assert_eq!(b.ui.screen, Screen::Title);
    b.ui.set_run(Some(Run { chapter: Chapter::Court, checkpoint: 3, ..Default::default() }));
    b.ui.settings.passport = b.ui.settings.legacy_passport();
    assert!(!b.items().contains(&Item::Levels), "the atlas lies on the table at home");
    b.wait(0.1);
    b.ui.chapter = Chapter::Home;
    b.ui.show_map();
    assert!(b.ui.screen == Screen::Levels && !b.ui.live_backdrop() && !b.ui.in_game());
    assert!(b.step(&confirm()).is_empty());
    b.step(&back());
    assert_eq!(b.ui.screen, Screen::Levels);
    assert!(b.step(&confirm()).is_empty());
    assert_eq!(b.step(&confirm()), [UiAction::Play { chapter: Chapter::Court, fresh: false }]);
    b.step(&back());
    b.step(&nav(0.0, 1.0));
    assert_eq!(b.ui.settings.passport.focus, "02");
    assert!(b.step(&confirm()).is_empty());
    assert_eq!(b.step(&confirm()), [UiAction::Play { chapter: Chapter::Harbour, fresh: true }]);
    b.step(&back());
    assert_eq!(b.step(&back()), [UiAction::Resume]);
    assert_eq!(b.ui.screen, Screen::Play);
    // Between two expeditions "Continue" goes on at home.
    b.ui.settings.passport.on_map = true;
    b.ui.screen = Screen::Title;
    b.wait(0.1);
    assert_eq!(b.choose(Item::Continue), [UiAction::Home]);
    assert_eq!(b.ui.settings.passport.focus, "02");
}

#[test]
fn pages_return_to_where_they_were_opened() {
    for root in [Screen::Title, Screen::Pause] {
        let mut b = Bench::new(root);
        b.wait(0.1);
        for (item, page) in [
            (Item::Options, Screen::Options),
            (Item::Controls, Screen::Controls),
        ] {
            b.choose(item);
            assert_eq!(b.ui.screen, page);
            assert_eq!(b.ui.live_backdrop(), root == Screen::Title);
            b.step(&back());
            assert_eq!(b.ui.screen, root);
            let rows = b.ui.rows(1280.0, 720.0);
            assert_eq!(
                rows[b.ui.menu.selected].item, item,
                "the row stays selected"
            );
        }
    }
}

#[test]
fn pause_resumes_with_the_same_button() {
    let mut b = Bench::new(Screen::Pause);
    b.wait(0.1);
    assert_eq!(b.step(&back()), [UiAction::Resume]);
    assert_eq!(b.ui.screen, Screen::Play);
}

#[test]
fn title_and_pause_offer_every_language_and_keep_the_checkpoint() {
    for root in [Screen::Title, Screen::Pause] {
        let mut b = Bench::new(root);
        let run = Run { checkpoint: 3, taken: vec![2, 5], ..Default::default() };
        b.ui.set_run(Some(run.clone()));
        b.wait(0.1);
        b.choose(Item::Options);
        b.option(Item::Language);
        for lang in [Lang::Es, Lang::Es419, Lang::En] {
            assert_eq!(b.step(&confirm()), [UiAction::Language(lang)]);
            assert_eq!(b.ui.value_text(Item::Language), lang.native_name());
            assert_eq!(b.ui.saved_run(), Some(&run));
        }
        // Tapping the left half of the choice cycles backwards.
        b.touch.active = true;
        assert_eq!(b.click(Item::Language), [UiAction::Language(Lang::Es419)]);
        b.step(&back());
        assert_eq!(b.ui.screen, root);
        assert_eq!(b.ui.settings().lang, Lang::Es419);
        assert_eq!(b.ui.saved_run(), Some(&run));
    }
}

#[test]
fn options_change_with_keys_and_apply_at_once() {
    let mut b = Bench::new(Screen::Pause);
    b.wait(0.1);
    b.choose(Item::Options);
    let first = b.ui.settings().lang;
    b.option(Item::Language);
    let out = b.step(&nav(1.0, 0.0));
    assert!(matches!(out[..], [UiAction::Language(l)] if l != first));
    for (item, expected) in [
        (Item::Music, [0.65, 0.85, 0.85]),
        (Item::Voice, [0.65, 0.85, 0.8]),
    ] {
        b.option(item);
        let out = b.step(&nav(-1.0, 0.0));
        let [UiAction::Volume { music, sfx, voice }] = out[..] else {
            panic!("{out:?}")
        };
        let close = [music, sfx, voice]
            .iter()
            .zip(expected)
            .all(|(a, b)| (a - b).abs() < 1e-3);
        assert!(close, "{out:?}");
    }
    b.option(Item::Sprint);
    assert_eq!(b.ui.settings().sprint, SprintMode::Hold);
    for mode in [SprintMode::Toggle, SprintMode::Off, SprintMode::Hold] {
        b.step(&confirm());
        assert_eq!(b.ui.settings().sprint, mode);
    }
    b.option(Item::InvertY);
    assert_eq!(b.step(&confirm()), [UiAction::InvertY(true)]);
    b.option(Item::Sensitivity);
    assert_eq!(b.step(&nav(1.0, 0.0)), [UiAction::Sensitivity(1.1)]);
    b.option(Item::Quality);
    for (quality, what) in [(Quality::Ultra, "one more"), (Quality::Lowest, "values wrap around")] {
        let out = b.step(&nav(1.0, 0.0));
        assert!(matches!(out[..], [UiAction::Video(v)] if v.quality == quality), "{what}: {out:?}");
    }
}

#[test]
fn single_choices_turn_the_preset_into_custom() {
    let mut b = Bench::new(Screen::Options);
    b.touch.height_px = 1080;
    b.wait(0.1);
    let preset = b.ui.settings().video;
    b.option(Item::Shafts);
    b.step(&nav(1.0, 0.0));
    assert!(b.ui.settings().video.is_custom());
    b.option(Item::Quality);
    b.step(&nav(-1.0, 0.0));
    b.step(&nav(-1.0, 0.0));
    assert_eq!(b.ui.settings().video, preset, "back from custom over ultra to high");

    b.option(Item::Scale);
    assert_eq!(b.ui.value_text(Item::Scale), "1920 × 1080  100%");
    b.step(&nav(-1.0, 0.0));
    assert_eq!(b.ui.value_text(Item::Scale), "1824 × 1026  95%");
    b.step(&nav(1.0, 0.0));
    assert!(!b.ui.settings().video.is_custom());
    // Many presets lie between two steps: 56% here.
    b.ui.settings.video.set_quality(Quality::Low);
    let before = b.ui.value_text(Item::Scale);
    for (step, custom) in [(1.0, true), (-1.0, false), (-1.0, true), (1.0, false)] {
        b.step(&nav(step, 0.0));
        assert_eq!(b.ui.settings().video.is_custom(), custom);
        assert_eq!(b.ui.value_text(Item::Scale) != before, custom);
    }
    // The preset renders at 0.8 but never more than 864 lines.
    b.touch.height_px = 2160;
    b.ui.settings.video.set_quality(Quality::Medium);
    b.wait(0.1);
    assert_eq!(b.ui.value_text(Item::Scale), "1536 × 864  40%");
}

#[test]
fn tabs_turn_with_shoulder_buttons_clicks_and_arrows() {
    for (screen, count) in [
        (Screen::Options, Section::all(false).len()),
        (Screen::Controls, 3),
    ] {
        let mut b = Bench::new(screen);
        b.wait(0.1);
        let tab = |b: &Bench| match screen {
            Screen::Options => b.ui.section,
            _ => b.ui.tab,
        };
        let page = |page| Input {
            page,
            ..Default::default()
        };
        b.select(Item::Back);
        let first = tab(&b);
        b.step(&page(1));
        assert_eq!(tab(&b), (first + 1) % count);
        assert_eq!(
            b.items()[b.ui.menu.selected],
            Item::Tabs,
            "the old row is gone"
        );
        b.step(&nav(-1.0, 0.0));
        b.step(&page(-1));
        assert_eq!(tab(&b), (first + count - 1) % count);
        // The middle of the bar.
        b.click(Item::Tabs);
        assert_eq!(tab(&b), count / 2);
    }
}

#[test]
fn full_screen_can_change_behind_the_menu() {
    for screen in [Screen::Title, Screen::Play, Screen::Pause, Screen::Options] {
        let mut b = Bench::new(screen);
        b.wait(0.1);
        let on = b.ui.settings().video.fullscreen;
        b.ui.set_fullscreen(!on);
        let out = b.step(&Input::default());
        assert!(matches!(out[..], [UiAction::Video(v)] if v.fullscreen != on));
        assert_eq!(b.ui.screen, screen);
        assert!(b.step(&Input::default()).is_empty(), "only once");
    }
}

#[test]
fn sliders_stop_at_their_limits() {
    let mut b = Bench::new(Screen::Options);
    b.wait(0.1);
    b.option(Item::Effects);
    for _ in 0..30 {
        b.step(&nav(1.0, 0.0));
    }
    assert_eq!(b.ui.settings().sfx, 1.0);
    assert!(
        b.step(&nav(1.0, 0.0)).is_empty(),
        "no action when nothing changes"
    );
}

#[test]
fn narrow_windows_can_still_be_clicked() {
    let mut b = Bench::new(Screen::Pause);
    b.aspect = 1.0;
    b.wait(0.1);
    let scale = paint::layout_scale(1.0);
    let rows = b.ui.rows(720.0 / scale, 720.0 / scale);
    let at = rows
        .iter()
        .find(|r| r.item == Item::Options)
        .map(|r| r.rect.center() * scale)
        .unwrap_or_default();
    for down in [true, false] {
        b.touch.pointer = Some((at, down));
        b.draw();
        b.step(&Input::default());
    }
    assert_eq!(b.ui.screen, Screen::Options);
}

#[test]
fn death_and_ending_ignore_early_presses() {
    for (screen, wait) in [(Screen::Dead, 0.6), (Screen::Ending, 3.1)] {
        let mut b = Bench::new(Screen::Play);
        b.wait(0.1);
        b.ui.return_to_map(Run::default(), true);
        b.ui.screen = screen;
        assert!(b.step(&confirm()).is_empty());
        assert_eq!(b.ui.screen, screen);
        b.wait(wait);
        let out = b.step(&confirm());
        if screen == Screen::Dead { assert_eq!(out, [UiAction::RestartCheckpoint]); }
        else { assert_eq!(out, [UiAction::Home]); }
    }
}

#[test]
fn she_returns_to_the_checkpoint_by_herself() {
    let dead = || {
        let mut b = Bench::new(Screen::Play);
        b.wait(0.1);
        b.ui.screen = Screen::Dead;
        b
    };
    let returns = |b: &mut Bench, seconds: f32| {
        (0..(seconds / DT) as u32).any(|_| b.step(&Input::default()) == [UiAction::RestartCheckpoint])
    };
    let mut b = dead();
    assert!(!returns(&mut b, screens::REVIVE - 0.2));
    assert!(returns(&mut b, 0.4));
    assert_eq!(b.ui.screen, Screen::Play);

    // Whoever moves on to leave the game has all the time to do it.
    let mut b = dead();
    b.wait(1.0);
    b.ui.menu.selected = 1;
    assert!(!returns(&mut b, screens::REVIVE * 2.0));
}

#[test]
fn a_new_game_starts_without_old_messages() {
    let mut b = Bench::new(Screen::Play);
    b.ui.say("ui.dead.text");
    b.wait(0.2);
    assert!(b.ui.talking());
    b.ui.screen = Screen::Title;
    b.step(&Input::default());
    b.ui.say("ui.dead.text");
    b.wait(0.1);
    assert!(!b.ui.talking(), "the title screen stays silent");
    b.step(&confirm());
    // The game emits its first line in the same frame in which it starts.
    b.ui.say("ui.ending.text");
    b.wait(0.1);
    assert!(b.ui.talking());
}

/// Loading and new games begin with a full ring, not with one that fills up from zero.
#[test]
fn health_starts_at_its_real_value() {
    let mut b = Bench::new(Screen::Play);
    b.step(&Input::default());
    assert!(!b.ui.hud.started, "nothing to go by before the first picture");
    b.step(&Input::default());
    assert_eq!(b.ui.hud.hp, 1.0);
    b.ui.screen = Screen::Title;
    b.choose(Item::NewGame);
    b.step(&Input::default());
    assert_eq!((b.ui.screen, b.ui.hud.hp), (Screen::Play, 1.0));
}

#[test]
fn a_late_screenshot_shows_current_values() {
    let mut b = Bench::new(Screen::Play);
    b.hud.hp = 0.0;
    b.draw();
    for _ in 0..60 {
        b.ui.update(DT, &Input::default(), &mut vec![]);
    }
    assert!(b.ui.undrawn.get() > 4);
    b.draw();
    assert_eq!(b.ui.undrawn.get(), 0);
}

/// Bounding box of everything that is text or an icon outline, in virtual pixels.
fn text_bounds(ui: &Ui, f: &UiFrame) -> (Vec2, Vec2) {
    // The leather rails use the full-bleed grain tile, down to the last pixel.
    let plain = |uv: Vec2| {
        uv == ui.fonts.white
            || [ui.fonts.soft, ui.fonts.grain]
                .iter()
                .any(|s| uv.cmpge(s.uv_min).all() && uv.cmple(s.uv_max).all())
    };
    let points = f
        .verts
        .iter()
        .filter(|v| v.color[3] > 0 && !plain(v.uv.into()))
        .map(|v| Vec2::from(v.pos));
    points.fold((Vec2::MAX, Vec2::MIN), |(a, b), p| (a.min(p), b.max(p)))
}

#[test]
fn text_bounds_ignore_full_bleed_grain_but_catch_a_clipped_label() {
    let ui = Ui::default();
    let mut frame = UiFrame::default();
    let mut p = Painter::new(&mut frame, &ui.fonts, ui.tex, 16.0 / 9.0, 720);
    p.sprite(paint::Rect::new(0., 0., p.w, p.h), ui.fonts.grain, Vec4::ONE);
    p.text(vec2(0., 40.), text::Align::Center, &text::sans(20.), "Atlas");
    p.finish();
    let (min, max) = text_bounds(&ui, &frame);
    assert!(min.x < 0. && max.x > 0. && max.x < 100.);
    assert!(min.y > 0. && max.y < 80.);
}

#[test]
fn text_stays_on_screen_at_every_aspect_and_language() {
    let screens = [
        Screen::Title,
        Screen::Play,
        Screen::Pause,
        Screen::Controls,
        Screen::Credits,
        Screen::Levels,
        Screen::Dead,
        Screen::Ending,
        Screen::Wardrobe,
    ];
    for lang in Lang::ALL {
        let _guard = in_language(lang);
        let mut b = Bench::new(Screen::Title);
        b.touch.active = true;
        b.hud = Hud {
            objective: "ui.credits.fonts_text",
            prompt: Some("ui.menu.restart"),
            boss: Some(("ui.credits.tools_text", 0.5, 2)),
            gems: 128,
            ..b.hud
        };
        b.ui.stats = Some(Stats {
            shots: 9999,
            hits: 9999,
            kills: 9999,
            deaths: 9999,
            seconds: 99999.0,
        });
        b.ui.set_run(Some(Run {
            checkpoint: 1,
            ..Default::default()
        }));
        // Exercise the whole map and the extra menu entries after a clear.
        b.ui.return_to_map(b.ui.saved_run().unwrap().clone(), true);
        for aspect in [
            4.0 / 3.0,
            16.0 / 10.0,
            16.0 / 9.0,
            20.0 / 9.0,
            21.0 / 9.0,
            1.0,
        ] {
            for screen in screens {
                b.aspect = aspect;
                b.ui.screen = screen;
                if screen == Screen::Play {
                    b.skip(0.1);
                    b.ui.say("ui.credits.fonts_text");
                    b.ui.hint("ui.credits.fonts_text");
                }
                b.skip(if screen == Screen::Play { 3.0 } else { 6.0 });
                let frame = b.draw();
                let (min, max) = text_bounds(&b.ui, &frame);
                let fits =
                    min.min_element() >= 2.0 && max.x <= 720.0 * aspect - 2.0 && max.y <= 718.0;
                assert!(
                    fits,
                    "{screen:?} {} at {aspect:.2}: {min} {max}",
                    lang.code()
                );
            }
            b.ui.screen = Screen::Options;
            for section in 0..b.ui.sections().len() {
                b.ui.section = section;
                b.skip(1.0);
                let rows = b.items().len();
                for selected in 0..rows {
                    b.ui.menu.selected = selected;
                    let frame = b.draw();
                    let (min, max) = text_bounds(&b.ui, &frame);
                    let fits = min.min_element() >= 2.0 && max.x <= 720.0 * aspect - 2.0;
                    assert!(
                        fits,
                        "options {section} {} at {aspect:.2}: {min} {max}",
                        lang.code()
                    );
                }
            }
        }
    }
}

/// The ending shows the credits in the narrowest card of the game.
#[test]
fn credits_stay_inside_their_card() {
    let ui = Ui::default();
    let icons = icons::IconSet {
        bindings: &ui.bindings,
        device: Device::KeyboardMouse,
        pad: Default::default(),
        minimal: false,
    };
    let card = paint::Rect::new(300.0, 234.0, 276.0, 360.0);
    for lang in Lang::ALL {
        let _guard = in_language(lang);
        let mut frame = UiFrame::default();
        let mut p = Painter::new(&mut frame, &ui.fonts, ui.tex, 16.0 / 9.0, 720);
        screens::draw_credits(&mut p, &icons, card, 16.0);
        p.finish();
        let (min, max) = text_bounds(&ui, &frame);
        let inside = min.cmpge(card.min - 2.0).all() && max.cmple(card.max + 2.0).all();
        assert!(inside, "{}: {min} {max}", lang.code());
    }
}

const ALL_ROWS: Context = Context {
    can_continue: true,
    can_return_home: true,
    can_open_map: true,
    slots: true,
    returning: false,
    starting_over: false,
    can_exit: true,
    touch: true,
    phone: false,
    section: Section::Display,
};
/// Every tab of the options, on a phone (`true`) and on a PC.
fn option_pages() -> impl Iterator<Item = (bool, Section)> {
    let on = |phone| Section::all(phone).iter().map(move |s| (phone, *s));
    on(false).chain(on(true))
}

/// Every label must fit its own box without shrinking so far that it becomes hard to read.
#[test]
fn menu_labels_keep_a_readable_size() {
    let ui = Ui::default();
    for lang in Lang::ALL {
        let _guard = in_language(lang);
        let menus = [Screen::Title, Screen::Pause, Screen::Dead, Screen::Ending, Screen::Wardrobe];
        let menus = menus.map(|screen| (screen, Section::Audio)).into_iter();
        let options = option_pages().map(|(_, section)| (Screen::Options, section));
        for (screen, section) in menus.chain(options) {
            let ctx = Context {
                section,
                ..ALL_ROWS
            };
            for r in menu::rows(screen, &ctx, 960.0, 720.0) {
                if r.item == Item::Tabs {
                    continue;
                }
                let (style, room) = if r.item.is_value() {
                    (text::sans(22.0), r.value_rect().min.x - r.rect.min.x - 50.0)
                } else {
                    (text::display(27.0).tracking(0.05), r.rect.size().x - 84.0)
                };
                if let Some(help) = r.item.help() {
                    let width = ui.fonts.width(&text::sans(18.0), t(help));
                    assert!(width < 780.0, "{} {help}: {width}", lang.code());
                }
                let label = t(r.item.label());
                let size = style.fit(&ui.fonts, label, room).size;
                assert!(
                    size > style.size * 0.8,
                    "{} \"{label}\" shrinks to {size}",
                    lang.code()
                );
            }
        }
    }
}

#[test]
fn phones_offer_what_their_screen_shows_and_start_at_60() {
    let mut b = Bench::new(Screen::Options);
    b.ui.phone = true;
    b.wait(0.1);
    b.option(Item::FrameLimit);
    for (refresh, offered) in [
        (60.0, vec![30, 60]),
        (59.94, vec![30, 60]),
        (90.0, vec![30, 60, 90]),
        (120.0, vec![30, 60, 90, 120]),
        (144.0, vec![30, 60, 90, 120, 144]),
        (0.0, vec![30, 60]),
    ] {
        b.ui.refresh = refresh;
        b.ui.settings.video.limit = 60;
        assert_eq!(b.ui.frame_limit(), 60, "at {refresh} Hz");
        let mut seen: Vec<_> = (0..offered.len())
            .map(|_| {
                b.step(&nav(1.0, 0.0));
                b.ui.frame_limit()
            })
            .collect();
        seen.sort();
        assert_eq!(seen, offered, "at {refresh} Hz");
    }
}

/// The options for fingers only bother those who use them.
#[test]
fn touch_options_appear_with_the_first_finger() {
    let mut b = Bench::new(Screen::Options);
    b.wait(0.1);
    b.option(Item::Sensitivity);
    assert!(!b.items().contains(&Item::TouchButtons));
    b.touch.active = true;
    b.wait(0.1);
    assert!(b.items().contains(&Item::TouchButtons));
    b.touch.active = false;
    b.wait(0.1);
    b.click(Item::TouchButtons);
    assert_eq!(
        b.ui.settings().touch,
        TouchLayout::Full,
        "they stay for the session"
    );
    b.select(Item::Stick);
    b.step(&nav(1.0, 0.0));
    assert_eq!(b.ui.settings().stick, StickView::WhenTouched);
    b.step(&nav(1.0, 0.0));
    assert_eq!(b.ui.settings().stick, StickView::Always);
    b.step(&nav(1.0, 0.0));
    assert_eq!(b.ui.settings().stick, StickView::Hidden);
}

#[test]
fn option_rows_are_big_enough_for_fingers() {
    for (phone, section) in option_pages() {
        let ctx = Context {
            phone,
            section,
            ..ALL_ROWS
        };
        for width in [960.0, 1280.0, 1560.0, 1680.0] {
            let rows = menu::rows(Screen::Options, &ctx, width, 720.0);
            let panel = menu::page_panel(width, 720.0);
            for pair in rows.windows(2) {
                assert!(
                    pair[1].rect.min.y >= pair[0].rect.max.y,
                    "{:?}",
                    pair[1].item
                );
            }
            for r in rows {
                assert!(r.rect.size().y >= 48.0, "{:?}", r.item);
                let inside = r.rect.min.cmpge(panel.min).all() && r.rect.max.cmple(panel.max).all();
                assert!(inside, "{:?} at {width}", r.item);
            }
        }
    }
}

#[test]
fn the_invisible_stick_is_shown_until_it_is_found() {
    let mut b = Bench::new(Screen::Play);
    b.touch.active = true;
    let vertices = |b: &mut Bench| b.draw().verts.len();
    b.wait(1.0);
    let lesson = vertices(&mut b);
    b.touch.stick = Some((vec2(200.0, 500.0), vec2(205.0, 500.0)));
    b.wait(1.5);
    assert!(!b.ui.settings().stick_known, "resting a thumb is no walk");
    b.touch.stick = Some((vec2(200.0, 500.0), vec2(200.0, 440.0)));
    b.wait(1.2);
    assert!(b.ui.settings().stick_known);
    let walking = vertices(&mut b);
    b.touch.stick = None;
    b.wait(0.1);
    assert_eq!(
        vertices(&mut b),
        walking,
        "nothing is drawn under the thumb"
    );
    assert!(walking < lesson);
    // A second game does not teach it again.
    b.ui.screen = Screen::Title;
    b.wait(0.1);
    b.ui.screen = Screen::Play;
    b.wait(1.0);
    assert!(b.ui.settings().stick_known);
}

#[test]
fn touch_buttons_and_their_names_stay_on_screen() {
    use touch::{Situation, tests::CALM};
    const PROMPTS: [&str; 13] = [
        "prompt.lower",
        "combat.prompt_yank",
        "prompt.chest",
        "prompt.climb",
        "prompt.focus",
        "prompt.grapple",
        "prompt.launch",
        "prompt.lever",
        "prompt.push",
        "prompt.release_block",
        "prompt.release_rope",
        "prompt.relic",
        "prompt.shrine",
    ];
    for lang in Lang::ALL {
        let _guard = in_language(lang);
        let mut b = Bench::new(Screen::Play);
        b.touch.active = true;
        b.touch.near = true;
        for aspect in [4.0 / 3.0, 16.0 / 9.0, 1560.0 / 720.0, 21.0 / 9.0] {
            for prompt in PROMPTS {
                b.aspect = aspect;
                b.hud.prompt = Some(prompt);
                let all = Situation {
                    prompt: Some(prompt),
                    fight: true,
                    burst: true,
                    hp: 0.2,
                    ..CALM
                };
                b.touch.buttons = Default::default();
                for (slot, want) in b.touch.buttons.iter_mut().zip(touch::wanted(&all, false, false)) {
                    slot.update(0.0, want);
                    slot.update(1.0, want);
                }
                b.skip(0.5);
                let frame = b.draw();
                let (min, max) = text_bounds(&b.ui, &frame);
                let fits =
                    min.min_element() >= 2.0 && max.x <= 720.0 * aspect - 2.0 && max.y <= 718.0;
                assert!(fits, "{prompt} {} at {aspect:.2}: {min} {max}", lang.code());
            }
        }
    }
}

/// `t` shows the key itself when a text is missing, and a hint nobody sends would never be seen.
#[test]
fn touch_hints_replace_real_ones() {
    for (key, own) in dialogue::TOUCH_HINTS {
        assert!(t(key) != key && t(own) != own, "{key} {own}");
        assert_eq!(dialogue::touch_hint(key), own);
    }
    assert_eq!(dialogue::touch_hint("hint.jump"), "hint.jump");
}

#[test]
fn outfits_are_chosen_at_the_wardrobe() {
    use crate::character::Outfit;
    {
        let mut b=Bench::new(Screen::Play);
        b.ui.chapter=Chapter::Home;
        b.wait(0.4);
        b.ui.open_wardrobe();
        b.wait(0.35);
        assert!(b.ui.visiting() && !b.ui.live_backdrop());
        assert_eq!(b.ui.settings().clothes.outfit, Outfit::Field);
        assert!(b.ui.fitting().is_some());
        for outfit in Outfit::ALL.into_iter().skip(1).chain([Outfit::Field]) {
            b.select(Item::Costume);
            b.step(&nav(1.,0.));
            assert_eq!(b.ui.settings().clothes.outfit,outfit);
            assert_eq!(b.items().contains(&Item::Beanie),outfit==Outfit::Winter);
            if outfit==Outfit::Winter {
                b.choose(Item::Beanie);
                assert!(b.ui.settings().clothes.hat);
            }
            // The choker goes with anything and stays on from one outfit to the next.
            let choker=b.ui.settings().clothes.choker;
            assert_eq!(choker,outfit!=Outfit::ALL[1],"{outfit:?}");
            b.choose(Item::Choker);
            assert_eq!(b.ui.settings().clothes.choker,!choker);
            if choker {b.choose(Item::Choker);}
        }
        b.select(Item::Costume);
        b.step(&nav(-1.,0.));
        b.choose(Item::Stance);
        let turn=|b:&Bench| b.ui.fitting().unwrap().0;
        b.step(&Input{page:1,..Default::default()});
        assert!((turn(&b)-std::f32::consts::FRAC_PI_4).abs()<1e-4);
        b.step(&Input{turn:0.3,..Default::default()});
        assert!((turn(&b)-std::f32::consts::FRAC_PI_4-0.3).abs()<1e-4);
        assert_eq!(b.ui.fitting().unwrap().1,1);
        assert_eq!(b.step(&back()),[UiAction::Resume]);
        assert_eq!(b.ui.screen,Screen::Play);
        assert_eq!(b.ui.settings().clothes.outfit,Outfit::Rain);
        assert!(b.ui.fitting().is_none());
    }
}

/// The page with the camera options on a television and on a phone: OPTIONS_SHOTS=directory.
#[test]
#[ignore = "needs a GPU and the OPTIONS_SHOTS variable"]
fn photo_game_options() {
    use crate::{chapter::Chapter, game::Game, gpu::Gpu, render::Renderer};
    let Some(dir) = std::env::var_os("OPTIONS_SHOTS").map(std::path::PathBuf::from) else { return };
    std::fs::create_dir_all(&dir).unwrap();
    for (name, size) in [("16x9", (1280, 720)), ("20x9", (1600, 720))] {
        let gpu = Gpu::new(None, size).expect("a GPU");
        let mut r = Renderer::new(&gpu, Quality::High);
        let mut g = Game::new(&gpu, &mut r, Chapter::Home);
        let target = gpu.offscreen();
        let view = target.create_view(&Default::default());
        let phone = name == "20x9";
        for lang in ["en", "es", "es-419"] {
            let _guard = in_language(Lang::from_code(lang).unwrap());
            (g.ui.settings.lang, g.ui.phone) = (Lang::from_code(lang).unwrap(), phone);
            (g.ui.screen, g.ui.section) = (Screen::Options, Section::all(phone).len() - 1);
            for _ in 0..60 { g.ui.update(DT, &Input::default(), &mut vec![]); }
            for (suffix, item) in [("", Item::CameraMotion), ("_body", Item::BodyPhysics)] {
                g.ui.menu.selected = g.ui.rows(size.0 as f32, size.1 as f32).iter().position(|r| r.item == item).expect("the option is on its page");
                for _ in 0..30 { g.ui.update(DT, &Input::default(), &mut vec![]); }
                let device = if phone { Device::Touch } else { Device::Gamepad };
                let frame = g.frame(size, &TouchView::default(), device);
                r.render(&gpu, &view, &frame);
                gpu.save_png(&target, &dir.join(format!("options_{name}_{lang}{suffix}.png"))).unwrap();
            }
        }
    }
}

#[test]
#[ignore = "GPU fitting room and actual pause menu. Optional KAIA_STUDIO=directory"]
fn photo_fitting_room() {
    use crate::{character::{Outfit,Clothes},game::Game,render::Renderer,gpu::Gpu,chapter::Chapter};
    let dir=std::env::var_os("KAIA_STUDIO").map(std::path::PathBuf::from);
    let lang=std::env::var("PLAY_LANG").unwrap_or_else(|_|"es-419".to_string());
    let _guard=in_language(Lang::from_code(&lang).unwrap());
    if let Some(dir)=&dir {std::fs::create_dir_all(dir).unwrap();}
    let wide=std::env::var("FIT_WIDTH").ok().map(|s|s.parse().unwrap()).unwrap_or(1280);
    let size=(wide,wide*9/16);
    let gpu=Gpu::new(None,size).expect("GPU for fitting room");
    let mut r=Renderer::new(&gpu,Quality::High);
    let mut g=Game::new(&gpu,&mut r,Chapter::Home);
    g.ui.settings.passport.focus="04".into();
    g.ui.open_wardrobe();
    let target=gpu.offscreen();
    let view=target.create_view(&Default::default());
    let touch=TouchView::default();
    let head=g.kaia.bone("head");
    // The glutes come last, behind the joints that some clothes bring along.
    let mut pose=g.kaia.draw(0.).palette;
    pose.truncate(pose.len()-2);
    let mesh=g.kaia.draw(0.).mesh;
    for _ in 0..40 {g.ui.update(DT,&Input::default(),&mut vec![]);}
    g.fit_clothes(&gpu,&mut r);
    let initial=r.skin_resources();
    let (only,mut shown)=(std::env::var("KAIA_OUTFIT").ok(),0);
    let keys=Outfit::ALL.map(|o|o.key().to_owned()).into_iter().chain(["winter+hat","expedition","dive+choker","winter+choker+hat"].map(String::from));
    for (index,key) in keys.enumerate().filter(|(_,k)|only.as_ref().is_none_or(|o|k==o)) {
        shown+=1;
        g.ui.settings.clothes=Clothes::from_key(&key).unwrap();
        g.fit_clothes(&gpu,&mut r);
        assert_eq!(r.skin_resources(),initial);
        for (k,(turn,stance)) in [(0,0),(1,0),(4,0),(6,1),(7,2)].into_iter().enumerate(){
            g.ui.fitting=(turn as f32*std::f32::consts::FRAC_PI_4,stance);
            g.ui.update(DT,&Input::default(),&mut vec![]);
            let mut frame=g.frame(size,&touch,Device::Gamepad);
            // KAIA_CLOSE=height fills the picture with what is there.
            if let Some(y)=std::env::var("KAIA_CLOSE").ok().and_then(|v|v.parse::<f32>().ok()) {
                frame.camera.eye=vec3(0.,y+0.1,2.);
                frame.camera.target=vec3(0.,y,0.);
                frame.camera.fov_y=0.34;
                frame.ui=Default::default();
            }
            if std::env::var_os("KAIA_WET").is_some() {frame.skinned[0].wet=Some(Box::new([[1.;4];32].map(Into::into)));}
            assert_eq!(frame.skinned.len(),1);
            assert_eq!(frame.skinned[0].mesh,mesh);
            r.render(&gpu,&view,&frame);
            assert!(r.can_draw(mesh),"part of {key} is not drawn");
            if let Some(dir)=&dir {
                let file=format!("{index}-{key}-{k}.png");
                gpu.save_png(&target,&dir.join(file)).unwrap();
            }
        }
        assert_eq!(g.kaia.bone("head"),head);
        assert_eq!(g.kaia.draw(0.).palette[..pose.len()],pose);
    }
    assert!(shown>0,"no outfit is called {only:?}");
    g.ui.screen=Screen::Play;
    let frame=g.frame(size,&touch,Device::Gamepad);
    assert!(frame.skinned.iter().any(|s|s.mesh==mesh));
}

#[test]
fn touch_can_turn_the_model_and_toggle_the_wool_hat() {
    use crate::character::Outfit;
    let mut b = Bench::new(Screen::Wardrobe);
    b.ui.phone = true;
    b.touch.active = true;
    b.aspect = 4./3.;
    b.wait(0.35);
    let tap = |b:&mut Bench, item:Item| {
        let row=b.ui.rows(960.,720.).into_iter().find(|r|r.item==item).unwrap();
        let spot = vec2(row.value_rect().max.x-16.,row.rect.center().y);
        for down in [true,false] {
            b.touch.pointer=Some((spot,down));
            b.draw();
            b.step(&Input::default());
        }
    };
    assert!(b.ui.fitting().is_some());
    for _ in 0..3 {tap(&mut b,Item::Costume);}
    assert_eq!(b.ui.settings().clothes.outfit,Outfit::Winter);
    tap(&mut b,Item::Beanie);
    assert!(b.ui.settings().clothes.hat);
    tap(&mut b,Item::Stance);
    assert_eq!(b.ui.fitting().map(|(a,b,_)|(a,b)), Some((0.,1)), "the rows do not turn her");
    // A swipe across Kaia turns her and ends over the rows without touching them.
    let before=(b.ui.menu.selected,b.ui.settings().clone());
    let swipe=|b:&mut Bench,at:Option<Vec2>| {
        b.touch.pointer=at.map(|p|(p,true));
        b.draw();
        assert!(b.step(&Input::default()).is_empty());
        b.ui.fitting().unwrap().0
    };
    assert_eq!(swipe(&mut b,Some(vec2(700.,400.))),0.);
    let right=swipe(&mut b,Some(vec2(800.,400.)));
    assert!((0.8..1.3).contains(&right),"{right}");
    let left=swipe(&mut b,Some(vec2(300.,300.)));
    assert!((left-(right-5.25).rem_euclid(std::f32::consts::TAU)).abs()<1e-3,"back past the front: {left}");
    let released=swipe(&mut b,None);
    assert_ne!(released,0.);
    b.wait(3.);
    let rest=b.ui.fitting().unwrap().0;
    b.wait(0.5);
    assert_eq!(b.ui.fitting().unwrap().0,rest,"she comes to rest");
    assert_eq!((b.ui.menu.selected,b.ui.settings().clone()),before);
    tap(&mut b,Item::Costume);
    assert!(!b.items().contains(&Item::Beanie));
    assert_eq!(b.ui.settings().clothes.outfit,Outfit::Casual);
    // Check both suits explicitly. Iterating Outfit::ALL alone would also
    // pass if one of the two disappeared from the selector.
    tap(&mut b, Item::Costume);
    assert_eq!(b.ui.settings().clothes.outfit, Outfit::Dive);
    tap(&mut b, Item::Costume);
    assert_eq!(b.ui.settings().clothes.outfit, Outfit::Reef);
    b.select(Item::Costume);
    b.step(&nav(-1., 0.));
    assert_eq!(b.ui.settings().clothes.outfit, Outfit::Dive);
    b.step(&nav(1., 0.));
    assert_eq!(b.ui.settings().clothes.outfit, Outfit::Reef);
}
