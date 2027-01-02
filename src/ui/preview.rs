//! Renders interface states to PNG on the CPU, to judge them without a GPU or a running game:
//! `UI_OUT=/some/folder cargo test --lib ui::preview -- --ignored`. `UI_ONLY=pause` filters by name and `UI_LANG=en` sets the language of all.
use super::{
    menu::Section,
    settings::TextSize,
    touch::{
        ATTACK, Layout, Situation,
        tests::{ALL, CALM},
    },
    *,
};
use crate::{input::PadStyle, types::TextureData};
use std::path::Path;

struct Canvas {
    w: u32,
    h: u32,
    /// Linear RGB.
    px: Vec<Vec3>,
}
fn to_linear(v: f32) -> f32 {
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}
fn to_srgb(v: f32) -> f32 {
    if v <= 0.0031308 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

impl Canvas {
    /// Stand-in for the 3D scene: bright sky over grass, the hardest background for white text.
    fn scene(w: u32, h: u32, brightness: f32) -> Self {
        let texel = |i: u32| {
            let (x, y) = ((i % w) as f32 / h as f32, (i / w) as f32 / h as f32);
            let hill = 0.62 + 0.05 * (x * 4.0).sin() + 0.02 * (x * 13.0).sin();
            let cloud = ((x * 5.0 + (y * 9.0).sin()).sin() * (y * 14.0 + x).sin()).max(0.0) * 0.5;
            let sky = vec3(0.20, 0.50, 0.88)
                .lerp(vec3(0.80, 0.92, 0.98), y / 0.62)
                .lerp(Vec3::ONE, cloud);
            let blades = 0.9 + 0.1 * (x * 190.0 + (y * 60.0).sin() * 3.0).sin();
            let grass =
                vec3(0.45, 0.68, 0.32).lerp(vec3(0.20, 0.42, 0.24), (y - hill) * 2.0) * blades;
            let c = if y < hill { sky } else { grass };
            (c.map(to_linear) * brightness).min(Vec3::ONE)
        };
        Self {
            w,
            h,
            px: (0..w * h).map(texel).collect(),
        }
    }
    /// Straight-alpha blending in linear space, like an sRGB render target.
    fn draw(&mut self, ui: &UiFrame, tex: &TextureData) {
        let scale = self.h as f32 / 720.0;
        for b in &ui.batches {
            for t in ui.verts[b.start as usize..(b.start + b.count) as usize].chunks_exact(3) {
                self.triangle(t, tex, scale);
            }
        }
    }
    fn triangle(&mut self, t: &[UiVertex], tex: &TextureData, scale: f32) {
        let p: [Vec2; 3] = std::array::from_fn(|i| Vec2::from(t[i].pos) * scale);
        let area = (p[1] - p[0]).perp_dot(p[2] - p[0]);
        if area.abs() < 1e-6 {
            return;
        }
        let min = p[0].min(p[1]).min(p[2]).max(Vec2::ZERO);
        let max = p[0]
            .max(p[1])
            .max(p[2])
            .min(vec2(self.w as f32, self.h as f32));
        for y in min.y as u32..max.y.ceil() as u32 {
            for x in min.x as u32..max.x.ceil() as u32 {
                let q = vec2(x as f32, y as f32) + 0.5;
                let edge = |a: usize, b: usize| (p[b] - p[a]).perp_dot(q - p[a]) / area;
                let k = [edge(1, 2), edge(2, 0), edge(0, 1)];
                if k.iter()
                    .zip([(1, 2), (2, 0), (0, 1)])
                    .all(|(k, e)| *k > 0.0 || (*k == 0.0 && owns(p[e.0], p[e.1], area)))
                {
                    self.blend((y * self.w + x) as usize, t, k, tex);
                }
            }
        }
    }
    fn blend(&mut self, i: usize, t: &[UiVertex], k: [f32; 3], tex: &TextureData) {
        let uv: Vec2 = (0..3).map(|n| Vec2::from(t[n].uv) * k[n]).sum();
        let linear = |c: [u8; 4]| {
            let c = Vec4::from(c.map(|v| v as f32 / 255.0));
            c.truncate().map(to_linear).extend(c.w)
        };
        let c: Vec4 = (0..3).map(|n| linear(t[n].color) * k[n]).sum();
        let texel = sample(tex, uv);
        self.px[i] = self.px[i].lerp(c.truncate() * texel.truncate(), c.w * texel.w);
    }
    fn save(&self, path: &Path) {
        let bytes: Vec<u8> = self
            .px
            .iter()
            .flat_map(|c| {
                c.to_array()
                    .map(|v| (to_srgb(v.clamp(0.0, 1.0)) * 255.0).round() as u8)
            })
            .collect();
        image::save_buffer(path, &bytes, self.w, self.h, image::ColorType::Rgb8)
            .expect("write preview");
    }
}
/// Tie-break so that a pixel on a shared edge is covered exactly once.
fn owns(a: Vec2, b: Vec2, area: f32) -> bool {
    let d = (b - a) * area.signum();
    d.y > 0.0 || (d.y == 0.0 && d.x < 0.0)
}
fn sample(tex: &TextureData, uv: Vec2) -> Vec4 {
    let p = uv * vec2(tex.w as f32, tex.h as f32) - 0.5;
    let f = p - p.floor();
    let at = |dx: i32, dy: i32| {
        let x = (p.x.floor() as i32 + dx).clamp(0, tex.w as i32 - 1);
        let y = (p.y.floor() as i32 + dy).clamp(0, tex.h as i32 - 1);
        let start = (y as u32 * tex.w + x as u32) as usize * 4;
        let texel = Vec4::from_array(std::array::from_fn(|i| tex.rgba[start+i] as f32 / 255.0));
        texel.truncate().map(to_linear).extend(texel.w)
    };
    let row = |dy: i32| at(0, dy) * (1.0 - f.x) + at(1, dy) * f.x;
    row(0) * (1.0 - f.y) + row(1) * f.y
}

const WON: Arsenal = Arsenal { weapon: Weapon::Blunderbuss, blunderbuss: true, loads: 7 };
/// One state of the interface to photograph.
struct Shot {
    name: String,
    size: (u32, u32),
    lang: Lang,
    device: Device,
    pad: PadStyle,
    screen: Screen,
    seconds: f32,
    brightness: f32,
    hud: Hud,
    touch: TouchView,
    prepare: fn(&mut Ui),
    /// On a touch screen, what could be done.
    situation: Situation,
    phone: bool,
    /// Tab of the options page.
    tab: usize,
}
impl Shot {
    fn new(name: impl Into<String>, screen: Screen) -> Self {
        let hud = Hud {
            hp: 0.72,
            medkits: 3,
            gems: 27,
            secrets: 2,
            focus: 0.6,
            objective: "ui.dead.text",
            ..Default::default()
        };
        Self {
            name: name.into(),
            size: (960, 540),
            lang: Lang::En,
            device: Device::KeyboardMouse,
            pad: PadStyle::Xbox,
            screen,
            seconds: 3.6,
            brightness: 1.0,
            hud,
            touch: TouchView::default(),
            prepare: |_| {},
            situation: CALM,
            phone: false,
            tab: 0,
        }
    }
    fn size(self, w: u32, h: u32) -> Self {
        Self {
            size: (w, h),
            ..self
        }
    }
    fn screen(self, screen: Screen) -> Self {
        Self { screen, ..self }
    }
    fn es(self) -> Self {
        Self {
            lang: Lang::Es,
            ..self
        }
    }
    fn device(self, device: Device) -> Self {
        let touch = TouchView {
            active: device == Device::Touch,
            ..self.touch.clone()
        };
        Self {
            device,
            touch,
            ..self
        }
    }
    fn doing(self, situation: Situation) -> Self {
        Self { situation, ..self }
    }
    /// A finger on that button.
    fn pressing(mut self, slot: usize) -> Self {
        self.touch.buttons[slot].down = true;
        self
    }
    fn at(self, seconds: f32) -> Self {
        Self { seconds, ..self }
    }
    fn hud(mut self, edit: impl FnOnce(&mut Hud)) -> Self {
        edit(&mut self.hud);
        self
    }
    fn lang(self, lang: Lang) -> Self {
        Self { lang, ..self }
    }
    fn prepare(self, prepare: fn(&mut Ui)) -> Self {
        Self { prepare, ..self }
    }

    fn take(&self, folder: &Path) {
        i18n::set(self.lang);
        let (fonts, tex) = font::Fonts::new(self.size.1, 8192);
        let mut ui = Ui::build(
            fonts,
            TexId(0),
            Settings {
                lang: self.lang,
                ..Default::default()
            },
        );
        (ui.screen, ui.phone, ui.refresh) = (self.screen, self.phone, 120.0);
        let aspect = self.size.0 as f32 / self.size.1 as f32;
        let want = if self.situation.layout.full {
            touch::everything()
        } else {
            touch::wanted(&self.situation, false, self.touch.stick.is_some())
        };
        let mut touch = TouchView {
            layout: self.situation.layout,
            near: self.situation.near,
            height_px: self.size.1,
            pad: self.pad,
            ..self.touch.clone()
        };
        let input = Input {
            device: self.device,
            ..Default::default()
        };
        let mut frame = UiFrame::default();
        let steps = (self.seconds * 60.0) as u32;
        for n in 0..steps {
            if n == 1 {
                (self.prepare)(&mut ui);
            }
            if self.screen == Screen::Options {
                ui.section = self.tab;
                ui.menu.selected = if ui.sections()[self.tab] == Section::Language { 1 } else { 2 };
            }
            for (slot, want) in touch.buttons.iter_mut().zip(want) {
                slot.update(1.0 / 60.0, want);
            }
            frame = UiFrame::default();
            ui.settings.touch = if self.situation.layout.full {
                TouchLayout::Full
            } else {
                TouchLayout::Minimal
            };
            ui.draw(&mut frame, aspect, &self.hud, &touch, self.device);
            ui.update(1.0 / 60.0, &input, &mut vec![]);
            ui.count_frame(1.0 / 60.0);
            ui.count_work(7.4, Some([1.2, 8.7, 2.1]));
        }
        let mut canvas = Canvas::scene(self.size.0, self.size.1, self.brightness);
        canvas.draw(&frame, &tex);
        canvas.save(&folder.join(format!("{}.png", self.name)));
        println!("{}: {} triangles", self.name, frame.verts.len() / 3);
    }
}

/// Every tab of the options in all languages, on a phone and on small and large windows.
fn options() -> Vec<Shot> {
    let (pc, phone) = (Section::all(false), Section::all(true));
    let mut all = vec![];
    for (w, h, sections, device) in [
        (1280, 720, pc, Device::Gamepad),
        (1920, 1080, pc, Device::KeyboardMouse),
        (3440, 1440, pc, Device::KeyboardMouse),
        (960, 720, pc, Device::Touch),
        (1560, 720, phone, Device::Touch),
    ] {
        for (lang, (tab, section)) in Lang::ALL
            .into_iter()
            .flat_map(|l| sections.iter().enumerate().map(move |s| (l, s)))
        {
            let name = format!("options_{w}x{h}_{}_{section:?}", lang.code());
            all.push(Shot {
                lang,
                phone: sections == phone,
                tab,
                ..Shot::new(name, Screen::Options).size(w, h).device(device)
            });
        }
    }
    all
}

/// The ways to the map: both pause menus, the map over an expedition and the question before leaving it.
fn journeys() -> Vec<Shot> {
    fn away(u: &mut Ui) {
        u.settings.passport.entries.entry(Chapter::Prologue).or_default().stamp = Some("2026-12-31".into());
        u.chapter = Chapter::Court;
        let run = Run { chapter: Chapter::Court, checkpoint: 2, ..Default::default() };
        u.land(run.clone(), true);
        u.land(run, false);
        u.screen = Screen::Pause;
    }
    fn open(u: &mut Ui) {
        away(u);
        u.open_map();
    }
    fn tap(u: &mut Ui) {
        let confirm = Btn { held: true, pressed: true, released: false };
        u.update(1.0 / 60.0, &Input { confirm, ..Default::default() }, &mut vec![]);
    }
    fn card(u: &mut Ui) {
        open(u);
        tap(u);
    }
    fn leave(u: &mut Ui) {
        open(u);
        u.settings.passport.focus = "00".into();
        tap(u);
        tap(u);
    }
    fn home(u: &mut Ui) {
        away(u);
        u.chapter = Chapter::Home;
        u.settings.passport.on_map = true;
    }
    fn table(u: &mut Ui) {
        home(u);
        u.settings.passport.focus = "00".into();
        u.open_map();
    }
    let states: [(&str, fn(&mut Ui)); 6] =
        [("pause", away), ("pause_home", home), ("table", table), ("over", open), ("card", card), ("leave", leave)];
    let mut all = vec![];
    for (w, h, device) in [(1280, 720, Device::KeyboardMouse), (1600, 720, Device::Touch), (960, 720, Device::Gamepad)] {
        for lang in Lang::ALL {
            for (state, prepare) in states {
                let name = format!("journey_{state}_{w}x{h}_{}", lang.code());
                all.push(Shot { lang, phone: device == Device::Touch, ..Shot::new(name, Screen::Pause).size(w, h).device(device).prepare(prepare).at(1.0) });
            }
        }
    }
    all
}

fn shots() -> Vec<Shot> {
    use {Device::*, Screen::*};
    fn known(u: &mut Ui) {
        u.settings.stick_known = true;
    }
    fn talk(u: &mut Ui) {
        u.say("ui.credits.art_text");
        u.hint("ui.controls.melee");
    }
    fn huge(u: &mut Ui) {
        known(u);
        u.settings.subtitles = TextSize::Huge;
        u.say("ui.credits.art_text");
        u.hint("hint.move");
    }
    let fight = |h: &mut Hud| {
        h.hp = 0.24;
        h.focus = 1.0;
        h.heat = 0.8;
        h.boss = Some(("ui.speaker.colossus", 0.62, 2));
        h.lock = Some((vec2(780.0, 300.0), 0.6));
        h.reticle = true;
    };

    let controls = |u: &mut Ui| u.open_page(Controls);
    let pad_controls = |u: &mut Ui| {
        u.open_page(Controls);
        u.tab = 1;
    };
    let touch_controls = |u: &mut Ui| {
        u.open_page(Controls);
        u.tab = 2;
    };
    let ended = |u: &mut Ui| {
        u.stats = Some(Stats {
            shots: 412,
            hits: 301,
            kills: 17,
            deaths: 4,
            seconds: 1534.0,
        });
    };
    let can_continue = |u: &mut Ui| {
        u.set_run(Some(Run {
            checkpoint: 2,
            ..Default::default()
        }))
    };
    fn both(u: &mut Ui) {
        u.set_run(Some(Run { chapter: Chapter::Court, checkpoint: 2, ..Default::default() }));
        u.settings.passport = u.settings.legacy_passport();
        if u.screen == Screen::Levels {
            u.settings.passport.on_map = true;
            u.show_map();
        }
    }
    fn card(u: &mut Ui, id: &str) {
        both(u);
        u.settings.passport.focus = id.into();
        let confirm = Btn { held: true, pressed: true, released: false };
        u.update(1.0 / 60.0, &Input { confirm, ..Default::default() }, &mut vec![]);
    }
    let prompt = |h: &mut Hud| h.prompt = Some("ui.controls.interact");

    let phone = |name: &str| Shot::new(name, Play).size(1560, 720).device(Touch).es();
    let battle = Situation {
        fight: true,
        near: true,
        burst: true,
        hp: 0.24,
        ..CALM
    };
    let held = TouchView {
        active: true,
        stick: Some((vec2(190.0, 540.0), vec2(230.0, 500.0))),
        ..Default::default()
    };
    vec![
        Shot::new("title", Title).prepare(can_continue),
        Shot::new("title_levels", Title).prepare(both).es(),
        Shot::new("title_levels_4x3", Title).size(800, 600).prepare(both),
        Shot::new("levels", Levels).size(1280, 720).prepare(both).es(),
        Shot::new("levels_port", Levels).size(1600, 900).lang(Lang::Es419).prepare(|u| card(u, "02")),
        Shot::new("levels_revisit", Levels).size(1280, 720).device(Gamepad).prepare(|u| card(u, "00")),
        Shot::new("levels_unavailable", Levels).size(960, 720).lang(Lang::Es419).prepare(|u| card(u, "06")),
        phone("levels_phone").screen(Levels).prepare(both),
        phone("levels_phone_card").screen(Levels).lang(Lang::Es419).prepare(|u| card(u, "court")),
        Shot::new("title_early", Title).at(1.1),
        Shot::new("title_es_4x3", Title)
            .size(800, 600)
            .es()
            .prepare(can_continue),
        Shot::new("title_21x9", Title).size(1260, 540),
        Shot::new("title_square", Title).size(600, 600),
        Shot::new("hud", Play).hud(prompt).prepare(|u| {
            u.hint("ui.controls.move");
            u.grapple_mark = Some(vec2(900.0, 180.0));
        }),
        Shot::new("hud_fight", Play).hud(fight),
        Shot::new("hud_cold", Play).hud(|h| (h.strain, h.stamina) = (0.6, Some((0.55, false, true)))),
        Shot::new("hud_hot", Play).es().hud(|h| h.strain = -0.8),
        Shot::new("hud_soaked", Play).es().hud(|h| h.damp = 0.7),
        // Before clouds and sunlit stone, while the objective is new and long after.
        Shot {
            brightness: 2.5,
            ..Shot::new("hud_bright_new", Play).es()
        },
        Shot {
            brightness: 2.5,
            ..Shot::new("hud_bright_later", Play).es().at(12.0)
        },
        Shot::new("hud_hidden", Play)
            .es()
            .hud(|h| h.cover = 1.0)
            .prepare(|u| {
                u.settings.video.show_fps = true;
                u.hint("hint.move");
            }),
        Shot::new("hud_hidden_fight", Play).hud(|h| {
            (h.cover, h.fight) = (1.0, true);
        }),
        phone("touch_hidden")
            .doing(Situation {
                layout: Layout {
                    size: 1.25,
                    ..CALM.layout
                },
                hide: true,
                ..CALM
            })
            .hud(|h| h.cover = 1.0)
            .prepare(|u| {
                known(u);
                u.settings.video.show_fps = true;
                u.settings.touch_opacity = 0.6;
                u.hint("hint.move");
            }),
        Shot::new("hud_huge_letters", Play)
            .size(1280, 720)
            .es()
            .prepare(huge)
            .hud(prompt)
            .at(3.0),
        Shot::new("hud_huge_letters_4x3", Play)
            .size(960, 720)
            .es()
            .prepare(huge)
            .hud(fight)
            .at(3.0),
        phone("touch_huge_letters")
            .doing(battle)
            .prepare(huge)
            .at(3.0),
        Shot {
            pad: PadStyle::PlayStation,
            ..Shot::new("hud_talk_es", Play)
                .es()
                .device(Gamepad)
                .hud(prompt)
                .prepare(talk)
                .at(2.6)
        },
        Shot::new("hud_talk_4x3", Play)
            .size(800, 600)
            .prepare(talk)
            .hud(fight)
            .at(2.6),
        phone("touch_calm").doing(CALM).prepare(known),
        phone("touch_first_time").prepare(|u| u.hint("hint.move")),
        phone("touch_tired_4x3")
            .size(960, 720)
            .lang(Lang::Es419)
            .doing(Situation { layout: Layout { size: 1.25, ..ALL }, ..battle })
            .hud(|h| {
                h.stamina = Some((0.21, true, false));
                h.slide_recharge = Some(0.525);
                h.objective = "objective.cross_cliffs";
            })
            .prepare(|u| u.hint("hint.move"))
            .at(2.0),
        phone("touch_parry_4x3")
            .size(960, 720)
            .lang(Lang::Es419)
            .doing(Situation { layout: Layout { size: 1.25, ..CALM.layout }, ..battle })
            .hud(|h| {
                h.stamina = Some((0.6, false, false));
                h.slide_recharge = Some(0.6);
                h.incoming = Some((vec2(480.0, 280.0), 0.16));
                h.objective = "objective.defeat_guardians";
            })
            .prepare(|u| u.hint("combat.hint_guard"))
            .at(2.0),
        phone("touch_hanging")
            .doing(Situation {
                state: MoveState::LedgeHang,
                hp: 0.4,
                floor: 2.0,
                ..CALM
            })
            .hud(|h| (h.prompt, h.hp) = (Some("prompt.climb"), 0.4))
            .prepare(known)
            .at(1.5),
        phone("touch_slip")
            .doing(Situation {
                state: MoveState::LedgeSlip,
                ..CALM
            })
            .hud(|h| h.prompt = Some("prompt.recover"))
            .prepare(|u| {
                known(u);
                u.hint("hint.slippery");
            }),
        phone("touch_focus")
            .doing(Situation {
                near: false,
                ..battle
            })
            .hud(fight)
            .prepare(|u| {
                known(u);
                u.hint("combat.hint_focus");
            }),
        phone("touch_grapple")
            .doing(Situation {
                grapple: true,
                ..CALM
            })
            .hud(|h| h.prompt = Some("prompt.grapple"))
            .prepare(|u| {
                known(u);
                u.hint("hint.grapple");
                u.grapple_mark = Some(vec2(900.0, 180.0));
            }),
        phone("touch_lever")
            .doing(Situation {
                prompt: Some("prompt.lever"),
                ..CALM
            })
            .hud(|h| h.prompt = Some("prompt.lever"))
            .prepare(known),
        phone("touch_fight")
            .doing(battle)
            .hud(fight)
            .prepare(|u| {
                known(u);
                u.hint("hint.shoot");
                u.say("ui.credits.art_text");
            })
            .at(2.0),
        phone("touch_hook_ready")
            .doing(Situation { prey: true, burst: false, ..battle })
            .hud(|h| {
                fight(h);
                (h.hook, h.prey) = (Some(1.0), Some(vec2(880.0, 260.0)));
            })
            .prepare(|u| {
                known(u);
                u.hint("combat.hint_pull");
            })
            .at(2.0),
        phone("touch_hook_waits")
            .doing(Situation { recharging: true, burst: false, ..battle })
            .hud(|h| {
                fight(h);
                h.hook = Some(0.6);
            })
            .prepare(known)
            .at(2.0),
        phone("touch_blunderbuss")
            .doing(Situation { arms: WON, ..battle })
            .hud(|h| {
                fight(h);
                h.arms = WON;
            })
            .prepare(|u| {
                known(u);
                u.hint("hint.touch.blunderbuss");
            })
            .at(2.0),
        phone("touch_boss")
            .doing(Situation {
                prompt: Some("combat.prompt_yank"),
                hp: 0.4,
                near: false,
                ..battle
            })
            .hud(fight)
            .prepare(|u| {
                known(u);
                u.hint("combat.hint_tear");
            })
            .pressing(ATTACK),
        phone("touch_fight_4x3")
            .size(960, 720)
            .doing(battle)
            .hud(fight)
            .prepare(|u| {
                known(u);
                u.say("ui.credits.art_text");
            }),
        phone("touch_hide_4x3")
            .size(960, 720)
            .doing(Situation { hide: true, ..CALM })
            .prepare(known),
        Shot {
            touch: held,
            ..phone("touch_stick").prepare(|u| {
                known(u);
                u.settings.stick = StickView::WhenTouched;
            })
        },
        phone("touch_full")
            .doing(Situation {
                layout: ALL,
                ..CALM
            })
            .prepare(|u| {
                talk(u);
                u.settings.stick = StickView::Always;
            })
            .hud(prompt)
            .at(4.0),
        phone("controls_touch")
            .screen(Pause)
            .prepare(touch_controls),
        phone("controls_touch_4x3")
            .size(960, 720)
            .screen(Pause)
            .prepare(touch_controls),
        phone("controls_touch_full")
            .doing(Situation {
                layout: ALL,
                ..CALM
            })
            .screen(Pause)
            .prepare(touch_controls),
        Shot::new("pause", Pause),
        Shot::new("pause_es_4x3", Pause).size(800, 600).es(),
        Shot::new("controls", Pause).prepare(controls),
        Shot::new("controls_pad_es", Pause)
            .es()
            .device(Gamepad)
            .prepare(pad_controls),
        Shot::new("credits", Credits),
        Shot::new("credits_es_4x3", Credits).size(800, 600).es(),
        Shot {
            brightness: 0.0,
            ..Shot::new("dead", Dead)
        },
        Shot {
            brightness: 0.0,
            ..Shot::new("dead_es_4x3", Dead).size(800, 600).es()
        },
        Shot::new("chapter", Play).prepare(|u| u.open_chapter()).at(2.2),
        Shot::new("chapter_es", Play)
            .prepare(|u| {
                u.chapter = Chapter::Court;
                u.open_chapter();
            })
            .lang(Lang::Es)
            .at(2.2),
        Shot::new("ending_court", Ending)
            .prepare(|u| u.chapter = Chapter::Court)
            .lang(Lang::Es)
            .at(6.0),
        Shot::new("harbour_chapter", Play)
            .prepare(|u| {
                u.chapter = Chapter::Harbour;
                u.open_chapter();
            })
            .lang(Lang::Es)
            .at(2.2),
        Shot::new("harbour_ending", Ending)
            .prepare(|u| u.chapter = Chapter::Harbour)
            .lang(Lang::Es)
            .at(6.0),
        Shot::new("ending", Ending).prepare(ended).at(6.0),
        Shot::new("ending_es_4x3", Ending)
            .size(800, 600)
            .es()
            .prepare(ended)
            .at(6.0),
    ]
}

#[test]
#[ignore = "writes images for a person to look at"]
fn gallery() {
    let Some(folder) = std::env::var_os("UI_OUT") else {
        panic!("set UI_OUT to an existing folder")
    };
    let only = std::env::var("UI_ONLY").unwrap_or_default();
    let forced = std::env::var("UI_LANG").ok();
    let forced = forced.and_then(|l| Lang::from_code(&l));
    for mut s in shots()
        .into_iter()
        .chain(options())
        .chain(journeys())
        .filter(|s| s.name.contains(only.as_str()))
    {
        s.lang = forced.unwrap_or(s.lang);
        s.take(Path::new(&folder));
    }
}
