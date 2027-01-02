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
fn changing_focus_never_flies_or_restarts_a_saved_expedition() {
    let mut u = ready();
    u.seen.get_mut().aspect = 1280. / 720.;
    u.seen.get_mut().device = Device::KeyboardMouse;
    let layout = Layout::new(1280., 720., false, &u.settings, &u.atlas);
    let before = u.settings.passport.clone();
    let row = layout.row(layout.list.unwrap(), 2);
    assert!(pointer(&mut u, row.center(), false).is_empty());
    assert_eq!(u.atlas.hover, Some(Hit::Pin(2)));
    assert_eq!(u.settings.passport, before);
    assert!(tap(&mut u, row.center()).is_empty());
    assert!(u.atlas.card && !u.atlas.restart);
    assert_eq!(u.settings.passport.index(), 2);
    let now = u.time;
    assert_eq!(u.atlas.turn(now, false), Some((before.index(), 0.)));
    assert!(u.atlas.turn(now, true).is_none());
    assert!(u.atlas.turn(now + 0.34, false).is_none());
    assert_eq!(u.settings.passport.entries, before.entries);
    // Once magnified, dragging the index must never move the chart.
    u.settings.passport.zoom_to(1.75);
    u.settings.passport.center();
    let before = u.settings.passport.clone();
    assert!(pointer(&mut u, row.center(), true).is_empty());
    assert!(pointer(&mut u, row.center() + Vec2::Y * 54., true).is_empty());
    assert!(pointer(&mut u, row.center() + Vec2::Y * 54., false).is_empty());
    assert_eq!(u.settings.passport, before);
}

#[test]
fn the_tools_and_pins_have_separate_touch_targets() {
    let mut u = ready();
    for w in [960., 1190., 1280., 1440., 1632., 2520.] {
        for touch in [false, true] {
            for collapsed in [false, true] {
                u.settings.passport.collapsed = collapsed;
                let l = Layout::new(w, 720., touch, &u.settings, &u.atlas);
                for (&r, hit) in l.tools.iter().zip(TOOLS) {
                    assert_eq!(l.hit(r.center(), &u.settings), Some(hit));
                    assert!(r.size().min_element() >= 48.);
                    assert!(r.min.x >= touch::safe_margin(w) && r.max.x <= w - touch::safe_margin(w));
                }
                let sheet = l.sheet(&u.settings.passport);
                assert!(sheet.size().x / sheet.size().y <= 1.601);
                for (i, d) in PLACES.iter().enumerate() {
                    let c = sheet.min + d.at * sheet.size();
                    for sign in [vec2(1., 1.), vec2(1., -1.), vec2(-1., 1.), vec2(-1., -1.)] {
                        assert_eq!(l.hit(c + sign * 23.99, &u.settings), Some(Hit::Pin(i)));
                    }
                }
            }
        }
    }
}

#[test]
fn the_observatory_stays_in_view_when_zooming_near_the_north_edge() {
    let mut u = ready();
    u.settings.passport.focus = "09".into();
    u.seen.get_mut().aspect = 1280. / 720.;
    let l = Layout::new(1280., 720., false, &u.settings, &u.atlas);
    let tool = |hit| l.tools[TOOLS.iter().position(|&h| h == hit).unwrap()].center();
    // Two fast wheel ticks should both be counted during the transition.
    for _ in 0..2 {
        u.seen.get_mut().touch.zoom = 0.18;
        assert!(u.update(STEP, &Input::default(), &mut vec![]).is_empty());
    }
    u.seen.get_mut().touch.zoom = 0.;
    u.update(0.08, &Input::default(), &mut vec![]);
    let target = 0.36f32.exp();
    assert!(u.settings.passport.zoom > 1. && u.settings.passport.zoom < target);
    u.update(0.2, &Input::default(), &mut vec![]);
    assert!((u.settings.passport.zoom - target).abs() < 1.0e-5);
    for _ in 0..3 {
        assert!(tap(&mut u, tool(Hit::Zoom(1))).is_empty());
    }
    u.update(0.21, &Input::default(), &mut vec![]);
    assert_eq!(u.settings.passport.zoom, 2.5);
    let sheet = l.sheet(&u.settings.passport);
    for point in [vec2(0.76, 0.026), vec2(0.934, 0.173), PLACES[10].at] {
        assert!(l.map.grow(-7.).contains(sheet.min + sheet.size() * point));
    }
    let offset = vec2(0.048, -0.038);
    u.settings.passport.pan += offset * 2.5;
    u.settings.reduced_motion = true;
    assert!(tap(&mut u, tool(Hit::Zoom(-1))).is_empty());
    let b = &u.settings.passport;
    assert!(b.zoom < 2.5 && u.atlas.zoom.is_none());
    assert!(((b.pan - b.centered_pan()) / b.zoom).distance(offset) < 1.0e-5);
}

#[test]
fn inspecting_an_old_map_at_home_does_not_change_the_save() {
    let mut u = ready();
    u.chapter = Chapter::Home;
    u.settings.passport.focus = "02".into();
    u.settings.passport.zoom = 1.47;
    u.settings.passport.pan = vec2(0.11, -0.24);
    let before = u.settings.passport.clone();
    u.show_map();
    let l = Layout::new(1280., 720., false, &u.settings, &u.atlas);
    let sheet = l.sheet(&u.settings.passport);
    assert!((sheet.max.y - l.map.max.y).abs() < 0.001);
    let port = sheet.min + PLACES[2].at * sheet.size();
    assert_eq!(l.hit(port, &u.settings), Some(Hit::Pin(2)));
    let cancel = Input { back: press().confirm, ..Default::default() };
    assert_eq!(u.update(STEP, &cancel, &mut vec![]), [UiAction::Resume]);
    assert_eq!(u.settings.passport, before);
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
    let map = Layout::new(1600., 720., true, &u.settings, &u.atlas).map;
    let point = map.min + map.size() * PLACES[2].at;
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
fn a_failed_return_keeps_the_live_expedition_until_retry_succeeds() {
    let mut u = ready();
    u.chapter = Chapter::Court;
    let away = Run { chapter: Chapter::Court, checkpoint: 2, ..Default::default() };
    u.land(away.clone(), true);
    u.return_to_map(away.clone(), false);
    u.atlas.save_error = true;
    let cancel = Input { back: press().confirm, ..Default::default() };
    assert!(u.update(STEP, &cancel, &mut vec![]).is_empty());
    assert_eq!(u.screen, Screen::Pause);
    assert!(!u.settings.passport.on_map && !u.atlas.save_error);
    assert_eq!(u.saved_run().unwrap().checkpoint, 2);
    u.return_to_map(away, false);
    u.atlas.save_error = true;
    assert_eq!(u.update(STEP, &press(), &mut vec![]), [UiAction::Home]);
    assert!(u.settings.passport.on_map);
    assert!(!u.settings.passport.cleared(Chapter::Court));
}

#[test]
fn journal_and_failure_recovery_are_independent_of_landing() {
    let mut u = ready();
    u.chapter = Chapter::Home;
    u.settings.passport.focus = "02".into();
    let book = u.settings.passport.clone();
    u.failed_flight(true);
    assert_eq!(
        u.update(STEP, &press(), &mut vec![]),
        [UiAction::Play { chapter: Chapter::Harbour, fresh: true }]
    );
    assert_eq!(u.settings.passport, book);
    u.failed_flight(true);
    let cancel = Input { back: press().confirm, ..Default::default() };
    u.update(STEP, &cancel, &mut vec![]);
    u.atlas.save_error = true;
    assert!(u.update(STEP, &cancel, &mut vec![]).is_empty());
    assert!(!u.atlas.save_error && u.screen == Screen::Levels);
    let layout = Layout::new(1280.0, 720.0, false, &u.settings, &u.atlas);
    let journal = TOOLS.iter().position(|&h| h == Hit::Journal).unwrap();
    tap(&mut u, layout.tools[journal].center());
    assert!(u.atlas.journal);
    u.update(STEP, &press(), &mut vec![]);
    assert!(u.atlas.gallery);
    let page = |dir| {
        draw::journal_buttons(layout.area).into_iter().find(|(_, hit)| *hit == Hit::Leaf(dir)).unwrap().0.center()
    };
    assert!(tap(&mut u, page(1)).is_empty());
    assert_eq!(u.settings.passport.index(), 3);
    assert!(u.atlas.gallery && u.atlas.journal);
    assert!(tap(&mut u, page(-1)).is_empty());
    assert_eq!(u.settings.passport.index(), 2);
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
        ("desk", 1440, Lang::Es, "court", Device::KeyboardMouse, false),
        ("collapsed", 1280, Lang::Es, "07", Device::KeyboardMouse, false),
        ("narrow", 1190, Lang::Es, "10", Device::KeyboardMouse, true),
        ("wide", 2240, Lang::En, "03", Device::Gamepad, false),
        ("small", 960, Lang::Es, "09", Device::Touch, false),
        ("list", 960, Lang::Es, "10", Device::Touch, false),
        ("journal_small", 960, Lang::Es, "09", Device::Touch, false),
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
        ("start_over", 1280, Lang::Es, "00", Device::KeyboardMouse, true),
        ("start_over_phone", 960, Lang::Es419, "00", Device::Touch, true),
    ] {
        if name == "atlas" {
            game.ui.atlas.finish = None;
        }
        i18n::set(lang);
        game.ui.settings.lang = lang;
        if name == "resume" {
            let visit = Run { checkpoint: 2, secrets: 5, taken: ids.to_vec(), ..Default::default() };
            game.ui.land(visit.clone(), true);
            game.ui.return_to_map(visit, false);
        }
        game.ui.settings.passport.focus = id.to_owned();
        game.ui.settings.passport.collapsed = name == "collapsed";
        game.ui.atlas.list = name == "list";
        game.ui.atlas.card = card;
        (game.ui.atlas.restart, game.ui.atlas.anew) = (name.starts_with("start_over"), name.starts_with("start_over"));
        game.ui.atlas.leaving = name.starts_with("start_over").then_some((Chapter::Prologue, true));
        game.ui.atlas.journal = matches!(name, "journal" | "journal_small" | "gallery");
        game.ui.atlas.gallery = name == "gallery";
        gpu.resize(w, 720);
        let tex = gpu.offscreen();
        let touch = TouchView { active: device == Device::Touch, height_px: 720, ..Default::default() };
        let f = game.frame(gpu.size, &touch, device);
        assert!(!f.ui.batches.is_empty());
        r.render(&gpu, &tex.create_view(&Default::default()), &f);
        gpu.save_png(&tex, &out.join(format!("{name}.png"))).unwrap();
    }
    let saved = game.ui.settings.passport.clone();
    for (name, screen, confirm) in [
        ("title_after_clear", Screen::Title, false),
        ("revisit", Screen::Pause, false),
        ("return", Screen::Pause, true),
        ("first_prologue", Screen::Pause, false),
    ] {
        if name == "first_prologue" {
            game.ui.settings.passport = Passport::default();
        }
        game.ui.screen = screen;
        game.ui.entered(screen);
        game.ui.returning = false;
        if confirm {
            let view = game.ui.seen.borrow().clone();
            game.ui.activate(Item::ReturnMap, &view, &mut vec![]);
            assert!(game.ui.returning);
        }
        game.ui.age = 2.;
        game.ui.logo_age = 6.;
        game.ui.menu.animate(0.2);
        let tex = gpu.offscreen();
        let touch = TouchView { height_px: 720, ..Default::default() };
        let f = game.frame(gpu.size, &touch, Device::KeyboardMouse);
        r.render(&gpu, &tex.create_view(&Default::default()), &f);
        gpu.save_png(&tex, &out.join(format!("{name}.png"))).unwrap();
    }
    game.ui.settings.passport = saved;
    game.ui.show_map();
    let mut pass = r.into_atlas(game.ui.atlas_texture()).unwrap();
    for (name, chapter, reduced, seconds, ready) in [
        ("flight", Chapter::Harbour, false, 1.35, true),
        ("loading", Chapter::Harbour, false, 6.0, false),
        ("reduced", Chapter::Harbour, true, 0.2, false),
        ("crossing", Chapter::Orrery, false, 1.45, true),
        ("arrival", Chapter::Orrery, false, 2.3, true),
    ] {
        game.ui.settings.reduced_motion = reduced;
        let tex = gpu.offscreen();
        let f = game.ui.flight_frame(gpu.size, chapter, seconds, ready);
        pass.draw(&gpu, &tex.create_view(&Default::default()), &f);
        gpu.save_png(&tex, &out.join(format!("{name}.png"))).unwrap();
    }
    if std::env::var_os("ATLAS_REEL").is_some() {
        atlas_reel(&mut game.ui, &gpu, &mut pass, out);
    }
}

/// Optional motion proof for art review. Exercise the same pointer paths as a player
/// and use the light loading pass after the scene is released.
fn atlas_reel(ui: &mut Ui, gpu: &Gpu, pass: &mut crate::render::AtlasPass, out: &std::path::Path) {
    let out = out.join("reel");
    std::fs::create_dir_all(&out).unwrap();
    let tex = gpu.offscreen();
    let view = tex.create_view(&Default::default());
    ui.settings = Settings::default();
    i18n::set(Lang::Es);
    ui.settings.lang = Lang::Es;
    ui.return_to_map(Run::default(), true);
    ui.chapter = Chapter::Home;
    let touch = TouchView { height_px: 720, ..Default::default() };
    for frame in 0..555 {
        let t = 4. + frame as f32 / 30.;
        ui.time = t;
        let mut f = UiFrame::default();
        if frame < 474 {
            let layout = Layout::new(1280., 720., false, &ui.settings, &ui.atlas);
            let click = match frame {
                39 => Some(Hit::Pin(1)),
                87 => Some(Hit::Pin(3)),
                124 => Some(Hit::Pin(8)),
                166 => Some(Hit::Pin(10)),
                277 => Some(Hit::Pin(0)),
                305 => Some(Hit::Journal),
                362 => Some(Hit::Gallery),
                399 => Some(Hit::CloseJournal),
                421 => Some(Hit::Pin(2)),
                _ => None,
            };
            if let Some(hit) = click {
                let q = if ui.atlas.journal {
                    draw::journal_buttons(layout.area).into_iter().find(|(_, h)| *h == hit).unwrap().0.center()
                } else if let Hit::Pin(i) = hit {
                    let sheet = layout.sheet(&ui.settings.passport);
                    sheet.min + sheet.size() * PLACES[i].at
                } else {
                    layout.tools[TOOLS.iter().position(|&h| h == hit).unwrap()].center()
                };
                assert!(tap(ui, q).is_empty());
            } else if (188..=271).contains(&frame) {
                ui.seen.get_mut().touch.zoom = match frame {
                    188 | 193 | 198 | 203 | 208 => 0.18,
                    240 | 245 | 250 | 255 | 260 => -0.18,
                    _ => 0.,
                };
                assert!(ui.update(STEP, &Input::default(), &mut vec![]).is_empty());
            }
            ui.draw(&mut f, 16. / 9., &Hud::default(), &touch, Device::KeyboardMouse);
        } else {
            if frame == 474 {
                let trip = ui.update(STEP, &press(), &mut vec![]);
                assert_eq!(trip, [UiAction::Play { chapter: Chapter::Harbour, fresh: true }]);
            }
            f = ui.flight_frame(gpu.size, Chapter::Harbour, (frame - 474) as f32 / 30., true);
        }
        pass.draw(gpu, &view, &f);
        gpu.save_png(&tex, &out.join(format!("{frame:04}.png"))).unwrap();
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
fn a_place_can_be_started_over_without_losing_its_suns() {
    use crate::world::level::build::Flag;
    let mut u = ready();
    let c = Chapter::Orrery;
    let found = super::super::expeditions::sun_ids(c)[..2].to_vec();
    let mut taken = found.clone();
    taken.extend([2, 3, 4]);
    let run = Run { chapter: c, checkpoint: 9, deeds: vec![Flag::Astrolabe], secrets: 2, gems: 7, medkits: 3, defeated: 5, taken, ..Default::default() };
    u.land(run.clone(), true);
    u.return_to_map(run, true);
    u.atlas.finish = None;
    let other = u.settings.clone();
    // Finished: the card offers a visit, and the same place from nothing.
    u.update(STEP, &press(), &mut vec![]);
    let down = Input { nav: Vec2::NEG_Y, ..Default::default() };
    u.update(STEP, &down, &mut vec![]);
    assert!(u.atlas.card && u.atlas.restart);
    assert!(u.update(STEP, &press(), &mut vec![]).is_empty() && u.atlas.leaving == Some((c, true)));
    assert_eq!(u.settings.run_of(c), other.run_of(c), "nothing is lost by asking");
    let cancel = Input { back: press().confirm, ..Default::default() };
    u.update(STEP, &cancel, &mut vec![]);
    assert!(u.atlas.card && u.atlas.leaving.is_none() && !u.atlas.anew);
    u.update(STEP, &press(), &mut vec![]);
    u.update(STEP, &down, &mut vec![]);
    let mut out = u.update(STEP, &press(), &mut vec![]);
    for _ in 0..240 { out.extend(u.update(STEP, &Input::default(), &mut vec![])); }
    assert_eq!(out, [UiAction::Play { chapter: c, fresh: true }]);
    let new = u.settings.departure(c, true).unwrap();
    assert_eq!((new.checkpoint, new.secrets, new.gems, new.medkits, new.defeated), (0, 2, 7, 3, 0));
    assert!(new.anew && new.deeds.is_empty() && new.taken == found);
    assert!(u.settings.passport.cleared(c));
    for k in Chapter::ALL.into_iter().filter(|k| *k != c) { assert_eq!(u.settings.run_of(k), other.run_of(k)); }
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

/// An expedition behind the map: nothing is lost by looking, and leaving asks first.
#[test]
fn an_expedition_waits_behind_the_map_until_she_departs() {
    let mut u = ready();
    u.chapter = Chapter::Court;
    let at = |checkpoint| Run { chapter: Chapter::Court, checkpoint, ..Default::default() };
    u.land(at(0), true);
    u.land(at(2), false);
    let cancel = Input { back: press().confirm, ..Default::default() };
    let down = Input { nav: -Vec2::Y, ..Default::default() };
    let pick = |u: &mut Ui, id: &str| {
        u.screen = Screen::Pause;
        assert!(u.open_map() && u.in_game());
        u.settings.passport.focus = id.into();
        assert!(u.update(STEP, &press(), &mut vec![]).is_empty());
    };
    // Her own place leads straight back.
    pick(&mut u, "court");
    assert_eq!(u.update(STEP, &press(), &mut vec![]), [UiAction::Resume]);
    assert_eq!(u.screen, Screen::Play);
    // Another one asks. Staying is the first answer.
    let before = u.settings.clone();
    pick(&mut u, "02");
    for answer in [press(), cancel] {
        assert!(u.update(STEP, &press(), &mut vec![]).is_empty());
        assert_eq!(u.atlas.leaving, Some((Chapter::Harbour, true)));
        assert!(u.update(STEP, &answer, &mut vec![]).is_empty());
        assert!(u.atlas.leaving.is_none() && u.atlas.card && u.screen == Screen::Levels);
    }
    assert_eq!((&u.settings.run, &u.settings.shelf), (&before.run, &before.shelf));
    u.update(STEP, &press(), &mut vec![]);
    u.update(STEP, &down, &mut vec![]);
    assert_eq!(u.update(STEP, &press(), &mut vec![]), [UiAction::Leave { chapter: Chapter::Harbour, fresh: true }]);
    assert_eq!(u.leave_for(at(3), Chapter::Harbour, true), [UiAction::Play { chapter: Chapter::Harbour, fresh: true }]);
    assert!(u.settings.passport.on_map && !u.in_game());
    assert_eq!((u.settings.passport.focus.as_str(), u.settings.passport.origin), ("02", Chapter::Court));
    assert_eq!(u.run_of(Chapter::Court).unwrap().checkpoint, 3);
    assert!(u.settings.resumable(Chapter::Court));
    // The same place from its beginning asks too, and is stamped without a flight.
    u.land(at(3), false);
    pick(&mut u, "court");
    u.update(STEP, &down, &mut vec![]);
    u.update(STEP, &press(), &mut vec![]);
    assert_eq!(u.atlas.leaving, Some((Chapter::Court, true)));
    u.update(STEP, &down, &mut vec![]);
    assert_eq!(u.update(STEP, &press(), &mut vec![]), [UiAction::Leave { chapter: Chapter::Court, fresh: true }]);
    assert!(u.leave_for(Run { gems: 4, defeated: 2, ..at(3) }, Chapter::Court, true).is_empty() && u.atlas.stamp.is_some());
    let new = u.run_of(Chapter::Court).unwrap();
    assert!(new.anew && (new.checkpoint, new.gems, new.defeated) == (0, 4, 0), "the place forgets, she keeps what she carries");
    assert_eq!(u.update(STEP, &press(), &mut vec![]), [UiAction::Play { chapter: Chapter::Court, fresh: true }]);
    // A save that needed a second try still goes where she wanted to.
    u.land(at(3), false);
    u.leave_for(at(3), Chapter::Harbour, true);
    u.atlas.save_error = true;
    u.atlas.bound = Some((Chapter::Harbour, true));
    assert_eq!(u.update(STEP, &press(), &mut vec![]), [UiAction::Play { chapter: Chapter::Harbour, fresh: true }]);
}

#[test]
fn a_click_on_the_open_card_departs_and_fingers_answer_the_question() {
    let mut u = ready();
    u.chapter = Chapter::Home;
    u.settings.passport.focus = "02".into();
    u.seen.get_mut().aspect = 1280. / 720.;
    u.seen.get_mut().device = Device::KeyboardMouse;
    u.screen = Screen::Play;
    u.open_map();
    let l = Layout::new(1280., 720., false, &u.settings, &u.atlas);
    let go = l.button(l.card.unwrap(), false).center();
    assert_eq!(tap(&mut u, go), [UiAction::Play { chapter: Chapter::Harbour, fresh: true }]);
    for w in [960., 1280., 1600.] {
        u.chapter = Chapter::Court;
        u.land(Run { chapter: Chapter::Court, checkpoint: 2, ..Default::default() }, true);
        u.screen = Screen::Pause;
        u.open_map();
        u.seen.get_mut().aspect = w / 720.;
        u.seen.get_mut().touch.active = true;
        u.settings.passport.focus = "02".into();
        u.atlas.card = true;
        let l = Layout::new(w, 720., true, &u.settings, &u.atlas);
        let go = l.button(l.card.unwrap(), false).center();
        for answer in [0, 1] {
            assert!(tap(&mut u, go).is_empty() && u.atlas.leaving.is_some());
            let [stay, leave] = draw::leave_buttons(l.area).map(|(r, _)| {
                assert!(r.size().min_element() >= 48. && r.min.x >= 0. && r.max.x <= w);
                r.center()
            });
            // Nothing beneath the question answers.
            assert!(tap(&mut u, l.tools[3].center()).is_empty() && u.atlas.leaving.is_some());
            let out = tap(&mut u, [stay, leave][answer]);
            assert_eq!(out.contains(&UiAction::Leave { chapter: Chapter::Harbour, fresh: true }), answer == 1);
            assert!(u.atlas.leaving.is_none() && u.screen == Screen::Levels);
        }
    }
}
