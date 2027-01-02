use super::*;
use crate::{
    game::{Game, STEP},
    input::{
        InputState,
        tests::{finger, slide},
    },
    render::Quality,
};

fn press() -> Input {
    Input { confirm: Btn { pressed: true, ..Default::default() }, ..Default::default() }
}
fn ready() -> Ui {
    let mut u = Ui::default();
    u.update(STEP, &Input::default(), &mut vec![]);
    u.return_to_map(Run::default(), true);
    u
}
fn pointer(u: &mut Ui, pos: Vec2, down: bool) -> Vec<UiAction> {
    u.seen.get_mut().touch.pointer = Some((pos, down));
    u.update(STEP, &Input::default(), &mut vec![])
}
fn tap(u: &mut Ui, pos: Vec2) -> Vec<UiAction> {
    assert!(pointer(u, pos, true).is_empty());
    pointer(u, pos, false)
}

#[test]
fn all_pins_can_be_inspected_but_only_real_chapters_can_be_loaded() {
    let mut u = ready();
    for w in [960.0, 1190.0, 1280.0, 1600.0] {
        for touch in [false, true] {
            u.seen.get_mut().touch.active = touch;
            u.seen.get_mut().aspect = w / 720.0;
            for (n, d) in PLACES.iter().enumerate() {
                u.atlas = Atlas::default();
                let l = Layout::new(w, 720.0, touch, &u.settings, &u.atlas);
                let pos = l.map.min + l.map.size() * d.at;
                assert_eq!(l.hit(pos, &u.settings), Some(Hit::Pin(n)));
                assert!(tap(&mut u, pos).is_empty());
                assert!(u.atlas.card && u.settings.passport.focus == d.id);
                let l = Layout::new(w, 720.0, touch, &u.settings, &u.atlas);
                for zoom in [1.0, 1.25, 1.75, 2.5] {
                    let mut book = u.settings.passport.clone();
                    book.zoom = zoom;
                    book.center();
                    let sheet = l.sheet(&book);
                    assert!(
                        l.map.grow(-29.0).contains(sheet.min + sheet.size() * d.at),
                        "hidden pin {} at {zoom}",
                        d.id
                    );
                }
                let button = l.button(l.card.unwrap(), false);
                let actions = tap(&mut u, button.center());
                match d.chapter {
                    None => {
                        assert!(actions.is_empty() && u.atlas.stamp.is_none());
                        assert!(u.update(STEP, &press(), &mut vec![]).is_empty());
                    }
                    Some(Chapter::Prologue) => assert!(u.atlas.stamp.is_some() && actions.is_empty()),
                    Some(chapter) => assert_eq!(actions, [UiAction::Play { chapter, fresh: true }]),
                }
            }
        }
    }
}

#[test]
fn pinch_and_drag_do_not_tap_the_map() {
    let mut u = ready();
    let mut input = InputState::new(None);
    let size = (1600, 720);
    u.seen.get_mut().aspect = 1600.0 / 720.0;
    let mut send = |u: &mut Ui, e| {
        input.event(&e, size);
        let i = input.poll(STEP, false);
        u.seen.get_mut().touch = input.touch();
        assert!(u.update(STEP, &i, &mut vec![]).is_empty());
    };
    let point = vec2(54.0, 78.0) + vec2(1492.0, 576.0) * PLACES[2].at;
    send(&mut u, finger(1, point, true));
    send(&mut u, finger(2, point + Vec2::X * 100.0, true));
    send(&mut u, slide(2, point + Vec2::X * 200.0));
    send(&mut u, finger(2, point, false));
    send(&mut u, finger(1, point, false));
    assert!(u.settings.passport.zoom > 1.8 && !u.atlas.card);
    let before = u.settings.passport.pan;
    send(&mut u, finger(3, point, true));
    send(&mut u, slide(3, point + Vec2::Y * 107.0));
    send(&mut u, finger(3, point, false));
    assert_ne!(u.settings.passport.pan, before);
    assert!(!u.atlas.card);
}

#[test]
fn pause_confirmation_can_be_cancelled_and_map_settings_keep_focus() {
    let mut u = ready();
    u.screen = Screen::Pause;
    let mut out = vec![];
    let view = u.seen.borrow().clone();
    let before = u.settings.clone();
    u.activate(Item::ReturnMap, &view, &mut out);
    assert!(u.returning);
    u.go_back(&mut out);
    assert!(!u.returning && out.is_empty());
    assert_eq!(u.settings, before);
    u.activate(Item::ReturnMap, &view, &mut out);
    u.activate(Item::SaveReturn, &view, &mut out);
    assert_eq!(out, [UiAction::ReturnMap]);
    u.return_to_map(Run { checkpoint: 3, ..Default::default() }, false);
    u.settings.passport.focus = "10".into();
    u.open_page(Screen::Options);
    assert!(!u.in_game() && !u.live_backdrop());
    u.adjust(Item::Language, 1, &mut out);
    u.go_back(&mut out);
    assert_eq!(u.screen, Screen::Levels);
    assert_eq!(u.settings.passport.focus, "10");
    assert_eq!(u.saved_run().unwrap().checkpoint, 3);
}

#[test]
fn journal_and_failure_recovery_are_independent_of_landing() {
    let mut u = ready();
    u.chapter = Chapter::Home;
    u.settings.passport.focus = "02".into();
    let book = u.settings.passport.clone();
    u.failed_flight(true);
    assert_eq!(u.update(STEP, &press(), &mut vec![]), [UiAction::Play { chapter: Chapter::Harbour, fresh: true }]);
    assert_eq!(u.settings.passport, book);
    u.failed_flight(true);
    let cancel = Input { back: press().confirm, ..Default::default() };
    u.update(STEP, &cancel, &mut vec![]);
    u.atlas.save_error = true;
    assert!(u.update(STEP, &cancel, &mut vec![]).is_empty());
    assert!(!u.atlas.save_error && u.screen == Screen::Levels);
    let layout = Layout::new(1280.0, 720.0, false, &u.settings, &u.atlas);
    tap(&mut u, layout.tools[1].center());
    assert!(u.atlas.journal);
    u.update(STEP, &press(), &mut vec![]);
    assert!(u.atlas.gallery);
    u.update(STEP, &cancel, &mut vec![]);
    u.update(STEP, &cancel, &mut vec![]);
    assert_eq!(u.settings.passport, book);
    assert!(!u.atlas.journal);
}

#[test]
#[ignore = "writes the in-game selector from the real GPU pass"]
fn atlas_screenshots() {
    let mut gpu = Gpu::new(None, (1280, 720)).expect("GPU");
    let mut r = Renderer::new(&gpu, Quality::Low);
    let mut game = Game::new(&gpu, &mut r, Chapter::Prologue);
    let out = std::path::Path::new("target/levels");
    std::fs::create_dir_all(out).unwrap();
    let ids = expeditions::sun_ids(Chapter::Prologue);
    let mut run = Run { checkpoint: 10, secrets: 3, taken: ids[..3].to_vec(), ..Default::default() };
    game.ui.land(Run::default(), true);
    run.stats.seconds = 1214.0;
    game.ui.return_to_map(run, true);
    for (name, w, lang, id, device, card) in [
        ("result", 1280, Lang::Es, "00", Device::KeyboardMouse, false),
        ("result_phone", 960, Lang::Es419, "00", Device::Touch, false),
        ("atlas", 1280, Lang::Es, "00", Device::KeyboardMouse, false),
        ("canopy", 1280, Lang::Es, "01", Device::KeyboardMouse, true),
        ("pass", 1280, Lang::Es, "04", Device::KeyboardMouse, true),
        ("roots", 1280, Lang::Es, "10", Device::KeyboardMouse, true),
        ("mine", 1280, Lang::Es, "06", Device::KeyboardMouse, true),
        ("keep", 1280, Lang::Es, "07", Device::KeyboardMouse, true),
        ("lagoon", 1280, Lang::Es, "05", Device::KeyboardMouse, true),
        ("orrery", 1280, Lang::Es, "09", Device::KeyboardMouse, true),
        ("basalt", 1280, Lang::Es, "08", Device::KeyboardMouse, true),
        ("necropolis", 1280, Lang::Es, "03", Device::KeyboardMouse, true),
        ("marenza", 1280, Lang::Es419, "02", Device::KeyboardMouse, true),
        ("unavailable", 1280, Lang::Es419, "06", Device::Gamepad, true),
        ("compact", 960, Lang::Es419, "court", Device::Touch, true),
        ("phone", 1560, Lang::Es, "00", Device::Touch, false),
        ("gamepad", 1280, Lang::En, "00", Device::Gamepad, true),
        ("journal", 1280, Lang::Es, "00", Device::KeyboardMouse, false),
        ("gallery", 1280, Lang::Es419, "00", Device::KeyboardMouse, false),
        ("resume", 1280, Lang::Es, "00", Device::Gamepad, true),
    ] {
        if name == "atlas" { game.ui.atlas.finish = None; }
        i18n::set(lang);
        game.ui.settings.lang = lang;
        if name == "resume" {
            let visit = Run { checkpoint: 2, secrets: 5, taken: ids.to_vec(), ..Default::default() };
            game.ui.land(visit.clone(), true);
            game.ui.return_to_map(visit, false);
        }
        game.ui.settings.passport.focus = id.to_owned();
        game.ui.atlas.card = card;
        game.ui.atlas.journal = matches!(name, "journal" | "gallery");
        game.ui.atlas.gallery = name == "gallery";
        gpu.resize(w, 720);
        let tex = gpu.offscreen();
        let touch = TouchView { active: device == Device::Touch, height_px: 720, ..Default::default() };
        let f = game.frame(gpu.size, &touch, device);
        assert!(!f.ui.batches.is_empty());
        r.render(&gpu, &tex.create_view(&Default::default()), &f);
        gpu.save_png(&tex, &out.join(format!("{name}.png"))).unwrap();
    }
    let mut pass = r.into_atlas(game.ui.atlas_texture()).unwrap();
    for (name, reduced, seconds, ready) in [
        ("flight", false, 1.35, true),
        ("loading", false, 6.0, false),
        ("reduced", true, 0.2, false),
    ] {
        game.ui.settings.reduced_motion = reduced;
        let tex = gpu.offscreen();
        let f = game.ui.flight_frame(gpu.size, Chapter::Harbour, seconds, ready);
        pass.draw(&gpu, &tex.create_view(&Default::default()), &f);
        gpu.save_png(&tex, &out.join(format!("{name}.png"))).unwrap();
    }
}

#[test]
fn finish_summary_is_for_a_clear_only_and_consumes_the_confirmation() {
    let mut u = ready();
    let mut run = Run::default();
    u.land(run.clone(), true);
    run.stats.seconds = 83.;
    u.return_to_map(run.clone(), false);
    assert!(u.atlas.finish.is_none());
    u.return_to_map(run.clone(), true);
    let first = u.atlas.finish.unwrap();
    assert!(!first.record && first.stats.seconds == 83.);
    assert_eq!(u.update(STEP, &press(), &mut vec![]), [UiAction::Home]);
    assert!(u.atlas.finish.is_none());
    u.land(run.clone(), true);
    run.stats.seconds = 72.;
    u.return_to_map(run, true);
    assert!(u.atlas.finish.unwrap().record);
}

#[test]
fn results_lead_home_or_back_to_the_start() {
    let clear = |u: &mut Ui| {
        let mut run = Run { chapter: Chapter::Court, ..Default::default() };
        u.chapter = Chapter::Court;
        u.land(run.clone(), true);
        run.stats.seconds = 61.;
        assert!(u.return_to_map(run, true));
        assert!(u.atlas.finish.is_some());
    };
    let side = Input { nav: Vec2::X, ..Default::default() };
    let cancel = Input { back: press().confirm, ..Default::default() };
    let mut u = ready();
    for i in [press(), cancel.clone()] {
        clear(&mut u);
        assert_eq!(u.update(STEP, &i, &mut vec![]), [UiAction::Home]);
        assert!(u.settings.passport.on_map && u.settings.passport.cleared(Chapter::Court));
    }
    let again = UiAction::Play { chapter: Chapter::Court, fresh: true };
    clear(&mut u);
    let up = Input { nav: Vec2::Y, ..Default::default() };
    assert!(u.update(STEP, &up, &mut vec![]).is_empty() && !u.atlas.restart);
    assert!(u.update(STEP, &side, &mut vec![]).is_empty());
    assert!(u.update(STEP, &press(), &mut vec![]).is_empty(), "the stamp comes first");
    assert_eq!(u.update(STEP, &press(), &mut vec![]), [again]);
    for (k, want) in [(0, UiAction::Home), (1, again)] {
        clear(&mut u);
        let l = Layout::new(1280., 720., false, &u.settings, &u.atlas);
        let mut out = pointer(&mut u, draw::finish_buttons(l.area)[k].center(), true);
        u.seen.get_mut().touch.pointer = None;
        out.extend(u.update(STEP, &press(), &mut vec![]));
        assert_eq!(out, [want]);
    }
    // The choice outlives a failed save.
    clear(&mut u);
    u.atlas.restart = true;
    u.atlas.save_error = true;
    assert!(u.update(STEP, &press(), &mut vec![]).is_empty());
    assert!(u.atlas.finish.is_some() && u.atlas.restart && !u.atlas.save_error);
    // A save that needed a second try still ends at home.
    u.chapter = Chapter::Court;
    u.return_to_map(Run { chapter: Chapter::Court, ..Default::default() }, false);
    u.atlas.save_error = true;
    assert_eq!(u.update(STEP, &press(), &mut vec![]), [UiAction::Home]);
    // At home the atlas closes beside the table.
    u.chapter = Chapter::Home;
    u.show_map();
    assert_eq!(u.update(STEP, &cancel, &mut vec![]), [UiAction::Resume]);
    assert_eq!(u.screen, Screen::Play);
}
