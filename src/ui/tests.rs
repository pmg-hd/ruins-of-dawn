//! Behaviour of the whole interface, driven the way the game drives it.
use super::*;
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
            .contains(&UiAction::RestartCheckpoint)
    );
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
fn options_change_with_keys_and_apply_at_once() {
    let mut b = Bench::new(Screen::Pause);
    b.wait(0.1);
    b.choose(Item::Options);
    let first = b.ui.settings().lang;
    b.select(Item::Language);
    let out = b.step(&nav(1.0, 0.0));
    assert!(matches!(out[..], [UiAction::Language(l)] if l != first));
    b.select(Item::Music);
    let out = b.step(&nav(-1.0, 0.0));
    assert!(
        matches!(out[..], [UiAction::Volume { music, .. }] if (music - 0.65).abs() < 1e-3),
        "{out:?}"
    );
    b.select(Item::InvertY);
    assert_eq!(b.step(&confirm()), [UiAction::InvertY(true)]);
    b.select(Item::Sensitivity);
    assert_eq!(b.step(&nav(1.0, 0.0)), [UiAction::Sensitivity(1.1)]);
    b.select(Item::Quality);
    assert_eq!(
        b.step(&nav(1.0, 0.0)),
        [UiAction::Quality(Quality::Low)],
        "values wrap around"
    );
}

#[test]
fn sliders_stop_at_their_limits() {
    let mut b = Bench::new(Screen::Options);
    b.wait(0.1);
    b.select(Item::Effects);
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
    for (screen, wait, action) in [
        (Screen::Dead, 0.6, UiAction::RestartCheckpoint),
        (Screen::Ending, 3.1, UiAction::QuitToTitle),
    ] {
        let mut b = Bench::new(Screen::Play);
        b.wait(0.1);
        b.ui.screen = screen;
        assert!(b.step(&confirm()).is_empty());
        assert_eq!(b.ui.screen, screen);
        b.wait(wait);
        assert_eq!(b.step(&confirm()), [action]);
    }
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
    let plain = |uv: Vec2| {
        uv == ui.fonts.white
            || (uv.cmpge(ui.fonts.soft.uv_min).all() && uv.cmple(ui.fonts.soft.uv_max).all())
    };
    let points = f
        .verts
        .iter()
        .filter(|v| v.color[3] > 0 && !plain(v.uv.into()))
        .map(|v| Vec2::from(v.pos));
    points.fold((Vec2::MAX, Vec2::MIN), |(a, b), p| (a.min(p), b.max(p)))
}

#[test]
fn text_stays_on_screen_at_every_aspect_and_language() {
    let screens = [
        Screen::Title,
        Screen::Play,
        Screen::Pause,
        Screen::Options,
        Screen::Controls,
        Screen::Credits,
        Screen::Dead,
        Screen::Ending,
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

/// Every label must fit its own box without shrinking so far that it becomes hard to read.
#[test]
fn menu_labels_keep_a_readable_size() {
    let ui = Ui::default();
    for lang in Lang::ALL {
        let _guard = in_language(lang);
        for screen in [
            Screen::Title,
            Screen::Pause,
            Screen::Options,
            Screen::Dead,
            Screen::Ending,
        ] {
            let ctx = Context {
                can_continue: true,
                can_exit: true,
                touch: true,
            };
            for r in menu::rows(screen, &ctx, 960.0, 720.0) {
                let (style, room) = if r.item.is_value() {
                    (text::sans(22.0), r.value_rect().min.x - r.rect.min.x - 50.0)
                } else {
                    (text::display(27.0).tracking(0.05), r.rect.size().x - 84.0)
                };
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

/// The options for fingers only bother those who use them.
#[test]
fn touch_options_appear_with_the_first_finger() {
    let mut b = Bench::new(Screen::Options);
    b.wait(0.1);
    let items = |b: &Bench| {
        b.ui.rows(1280.0, 720.0)
            .iter()
            .map(|r| r.item)
            .collect::<Vec<_>>()
    };
    assert_eq!(items(&b).len(), 7, "six options and the way back");
    b.touch.active = true;
    b.wait(0.1);
    assert_eq!(items(&b).len(), 9);
    b.touch.active = false;
    b.wait(0.1);
    assert_eq!(items(&b).len(), 9, "they stay for the session");

    b.click(Item::TouchButtons);
    assert_eq!(b.ui.settings().touch, TouchLayout::Full);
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
    for touch in [false, true] {
        let ctx = Context {
            can_continue: true,
            can_exit: true,
            touch,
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
    const PROMPTS: [&str; 12] = [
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
                for (slot, want) in b.touch.buttons.iter_mut().zip(touch::wanted(&all, false)) {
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
