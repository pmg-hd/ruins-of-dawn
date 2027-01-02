//! Drawing of the title, menus, death screen and ending.
use super::{
    Screen, Ui, View,
    hud::play_time,
    icons::{self, Icon, IconSet},
    logo,
    menu::{self, Item, Row},
    paint::{Painter, Rect},
    settings::TouchLayout,
    text::{Align, Paragraph, display, sans},
    theme::{self, ease_back, ease_in_out, ease_out, ramp},
};
use crate::{
    i18n::{Lang, t, tf},
    input::Action,
    types::*,
};

/// Icon and description of every line of the controls page.
const CONTROLS: [(Icon, &str); 20] = [
    (Icon::Move, "ui.controls.move"),
    (Icon::Look, "ui.controls.look"),
    (Icon::Do(Action::Jump), "ui.controls.jump"),
    (Icon::Do(Action::Sprint), "ui.controls.sprint"),
    (Icon::Do(Action::Slide), "ui.controls.slide"),
    (Icon::Do(Action::Dodge), "ui.controls.dodge"),
    (Icon::Do(Action::Interact), "ui.controls.interact"),
    (Icon::Do(Action::Grapple), "ui.controls.grapple"),
    (Icon::Do(Action::Fire), "ui.controls.fire"),
    (Icon::Do(Action::Aim), "ui.controls.aim"),
    (Icon::Do(Action::SecondWeapon), "ui.controls.weapon"),
    (Icon::Do(Action::Melee), "ui.controls.melee"),
    (Icon::Do(Action::Kick), "ui.controls.kick"),
    (Icon::Do(Action::Guard), "ui.controls.guard"),
    (Icon::Do(Action::Heal), "ui.controls.heal"),
    (Icon::Do(Action::Crouch), "ui.controls.crouch"),
    (Icon::Do(Action::Walk), "ui.controls.walk"),
    (Icon::Do(Action::Lamp), "ui.controls.lamp"),
    (Icon::Do(Action::Pause), "ui.controls.pause"),
    // Last: fingers tap it in the pause menu, which needs no explanation.
    (Icon::Do(Action::Map), "ui.controls.map"),
];
/// The same for a touch screen that only shows the useful buttons.
const CONTROLS_MINIMAL: [(Icon, &str); 15] = [
    (Icon::Move, "ui.controls.touch_move"),
    (Icon::Look, "ui.controls.touch_look"),
    (Icon::Do(Action::Jump), "ui.controls.jump"),
    (Icon::Do(Action::Interact), "ui.controls.touch_use"),
    (Icon::Do(Action::Grapple), "ui.controls.grapple"),
    (Icon::Do(Action::Fire), "ui.controls.touch_fire"),
    (Icon::Do(Action::SwapWeapon), "ui.controls.weapon"),
    (Icon::Do(Action::Sprint), "ui.controls.touch_sprint"),
    (Icon::Do(Action::Slide), "ui.controls.slide"),
    (Icon::Do(Action::Melee), "ui.controls.touch_melee"),
    (Icon::Do(Action::Kick), "ui.controls.kick"),
    (Icon::Do(Action::Guard), "ui.controls.guard"),
    (Icon::Do(Action::Dodge), "ui.controls.touch_dodge"),
    (Icon::Do(Action::Heal), "ui.controls.touch_heal"),
    (Icon::Do(Action::Pause), "ui.controls.pause"),
];
pub const TABS: [(Device, &str); 3] = [
    (Device::KeyboardMouse, "ui.controls.keyboard"),
    (Device::Gamepad, "ui.controls.gamepad"),
    (Device::Touch, "ui.controls.touch"),
];
/// Heading and body of each block of the credits.
const CREDITS: [(&str, &str); 6] = [
    ("ui.credits.game", "ui.credits.game_text"),
    ("ui.credits.art", "ui.credits.art_text"),
    ("ui.credits.voice", "ui.credits.voice_text"),
    ("ui.credits.sound", "ui.credits.sound_text"),
    ("ui.credits.fonts", "ui.credits.fonts_text"),
    ("ui.credits.tools", "ui.credits.tools_text"),
];

/// Seconds before the ending accepts input, so that nobody skips it by accident.
/// Seconds that the title card of a chapter stays.
pub const CARD: f32 = 4.4;
pub const ENDING_DELAY: f32 = 3.0;
pub const DEAD_DELAY: f32 = 0.5;
/// Seconds until she returns to the checkpoint by herself, unless the player is about to choose something else.
pub const REVIVE: f32 = 4.0;

impl Ui {
    pub(super) fn draw_screen(&self, p: &mut Painter, view: &View, icons: &IconSet) {
        let show = ease_out(ramp(self.age, 0.0, 0.35));
        match self.screen {
            Screen::Play => {}
            Screen::Title => self.draw_title(p),
            Screen::Pause if self.house.panel.is_some() => {
                self.draw_home_panel(p,icons);
            }
            Screen::Pause if self.returning || self.starting_over => {
                backdrop(p, 0.74);
                let c = vec2(p.w, p.h) * 0.5;
                panel(p, Rect::centered(c, 640.0, 284.0));
                let key = if self.starting_over { "ui.start_over_note" } else if self.settings.session_only { "ui.playtest.return" } else { "ui.confirm_return" };
                let q = Paragraph::balanced(p.fonts, icons, t(key), sans(22.0), 570.0);
                p.paragraph(c - vec2(0.0, 60.0 + q.height() * 0.5), Align::Center, &q, usize::MAX, icons);
                let rows = self.rows(p.w, p.h);
                rows.iter().for_each(|r| self.draw_row(p, r, &rows));
            }
            Screen::Pause => self.draw_pause(p, view, icons, show),
            Screen::Wardrobe => {
                p.with_alpha(show, |p| self.draw_fitting(p,icons));
            }
            Screen::Options => self.page(p, "ui.menu.options", show, |p, rows| {
                self.draw_options(p, icons, rows);
            }),
            Screen::Controls => self.page(p, "ui.menu.controls", show, |p, rows| {
                self.draw_controls(p, icons, rows);
            }),
            Screen::Credits => self.page(p, "ui.menu.credits", show, |p, rows| {
                let panel = menu::page_panel(p.w, p.h);
                let r = Rect {
                    min: panel.min + vec2(60.0, 104.0),
                    max: panel.max - vec2(60.0, 80.0),
                };
                draw_credits(p, icons, r, 19.0);
                rows.iter().for_each(|r| self.draw_row(p, r, rows));
            }),
            Screen::Levels => self.draw_atlas(p, icons),
            Screen::Dead => self.draw_dead(p, show),
            Screen::Ending => self.draw_ending(p, view, icons),
        }
        if matches!(
            self.screen,
            Screen::Pause | Screen::Options | Screen::Controls | Screen::Credits | Screen::Wardrobe
        ) {
            p.with_alpha(show, |p| draw_footer(p, icons));
        }
    }

    fn draw_title(&self, p: &mut Painter) {
        let c = menu::title_center(p.w);
        side_shade(p, c * 2.35, 0.86);
        let rows = self.rows(p.w, p.h);
        let top = rows.first().map_or(p.h, |r| r.rect.min.y);
        shade_rows(p, &rows, ramp(self.logo_age, logo::DURATION * 0.6, 0.6));
        logo::draw(
            p,
            vec2(c, top * 0.5 + 14.0),
            (c * 1.72).min(560.0),
            t("game.title"),
            self.logo_age,
        );
        for (i, r) in rows.iter().enumerate() {
            let show = ease_out(ramp(
                self.logo_age,
                logo::DURATION * 0.6 + i as f32 * 0.08,
                0.5,
            ));
            p.with_alpha(show, |p| {
                p.with_offset(vec2((show - 1.0) * 26.0, 0.0), |p| {
                    self.draw_row(p, r, &rows)
                });
            });
        }
    }

    fn draw_pause(&self, p: &mut Painter, view: &View, icons: &IconSet, show: f32) {
        p.with_alpha(show, |p| {
            backdrop(p, 0.62);
            let c = menu::pause_center(p.w);
            side_shade(p, c * 2.4, 0.7);
            p.with_offset(vec2((show - 1.0) * 30.0, 0.0), |p| {
                let rows = self.rows(p.w, p.h);
                let top = rows.first().map_or(0.0, |r| r.rect.min.y);
                let title = if self.settings.session_only { "ui.playtest.title" } else { "ui.pause.title" };
                heading(p, vec2(c, top - 74.0), title, 340.0, self.age);
                rows.iter().for_each(|r| self.draw_row(p, r, &rows));
                // The one row with a button of its own.
                if let Some(r) = rows.iter().find(|r| r.item == Item::Levels && icons.device != Device::Touch) {
                    icons.draw(p, Icon::Do(Action::Map), r.rect.center() + vec2(174.0, 0.0), 22.0);
                }
            });
            p.with_offset(vec2((1.0 - show) * 30.0, 0.0), |p| {
                if self.chapter == crate::chapter::Chapter::Home {
                    self.draw_home_record(p)
                } else { draw_journal(p, view, icons) }
            });
        });
    }

    /// Centred panel with a title, shared by options, controls and credits.
    fn page(
        &self,
        p: &mut Painter,
        title: &str,
        show: f32,
        content: impl FnOnce(&mut Painter, &[Row]),
    ) {
        p.with_alpha(show, |p| {
            backdrop(p, 0.68);
            p.with_offset(vec2(0.0, (1.0 - show) * 18.0), |p| {
                let r = menu::page_panel(p.w, p.h);
                panel(p, r);
                heading(
                    p,
                    vec2(p.w * 0.5, r.min.y + 48.0),
                    title,
                    r.size().x * 0.5,
                    self.age,
                );
                let rows = self.rows(p.w, p.h);
                content(p, &rows);
            });
        });
    }

    fn draw_row(&self, p: &mut Painter, row: &Row, rows: &[Row]) {
        let index = rows.iter().position(|r| r.item == row.item).unwrap_or(0);
        let glow = self.menu.glow.get(index).copied().unwrap_or(0.0);
        if row.item.is_value() {
            self.draw_value_row(p, row, glow);
        } else {
            let slot;
            let label = if row.item == Item::Continue && !self.settings.other_slots.is_empty() {
                slot = format!("{} · {}", t(row.item.label()), tf("ui.slot", &[("n", &self.settings.passport.slot.to_string())]));
                &slot
            } else if row.item == Item::Restart && self.chapter == crate::chapter::Chapter::Home {
                t(if self.house.clock.is_some_and(|(_,k)|k<crate::world::level::home::STAGES){"home.backlap"}else{"home.reset"})
            } else if row.item == Item::SaveReturn && self.settings.session_only {
                t("ui.pause_map")
            } else { t(row.item.label()) };
            draw_button(p, row, glow, self.time, label);
        }
    }

    fn draw_fitting(&self,p:&mut Painter,icons:&IconSet) {
        let bounds=menu::page_panel(p.w,p.h);
        let rows=self.rows(p.w,p.h);
        let card=menu::wardrobe_card(p.w,p.h);
        let top=card.min.y;
        let shade=theme::ABYSS;
        p.gradient(Rect::new(0.,0.,p.w,top+40.),[shade,shade,shade.with_w(0.),shade.with_w(0.)]);
        heading(p,vec2(p.w*0.5,bounds.min.y+48.),"wear.title",500.,self.age);
        panel(p,card);
        let k=self.settings.clothes.outfit;
        let styles=crate::character::Outfit::ALL;
        let index=styles.iter().position(|&x|x==k).unwrap_or_default();
        let c=vec2(card.center().x,card.min.y+40.);
        let name=t(&format!("wear.{}",k.key())).to_owned();
        p.text(c,Align::Center,&display(28.).tracking(0.055).color(theme::GOLD_BRIGHT),&name);
        for i in 0..styles.len() {
            let at=c+vec2((i as f32-(styles.len()-1) as f32*0.5)*17.,27.);
            if i==index {p.star(at,7.,0.,theme::GOLD);} else {p.diamond(at,2.2,theme::MIST.with_w(0.57));}
        }
        rows.iter().for_each(|r| self.draw_row(p,r,&rows));
        let hint=t(match icons.device {
            Device::KeyboardMouse => "wear.drag",
            Device::Touch => "wear.swipe",
            Device::Gamepad => "wear.stick",
        });
        // Above her head, see the camera in `Studio::show`.
        let x=p.w*0.5+p.h*0.5*1.16/1.49*(p.w/p.h*0.75).min(1.);
        let room=2.*(p.w-x).min(x-card.max.x)-20.;
        let hint=Paragraph::balanced(p.fonts,icons,hint,sans(18.).color(theme::MIST),room);
        p.paragraph(vec2(x,top+2.),Align::Center,&hint,usize::MAX,icons);
        // What the cloth is like, and what people say about the place marked on her map. The rest is up to the player.
        let about=t(&format!("wear.{}.about",k.key())).to_owned();
        let place=&super::atlas::PLACES[self.settings.passport.index()];
        let note=if place.chapter.is_some_and(|c|c!=crate::chapter::Chapter::Prologue) {
            tf("wear.rumour",&[("place",&place.text("region")),("note",&place.text("sky"))])
        } else {t("wear.note").to_owned()};
        p.text(vec2(c.x,top+97.),Align::Center,&sans(17.).color(theme::IVORY).fit(p.fonts,&about,497.),&about);
        let note=Paragraph::balanced(p.fonts,icons,&note,sans(17.).color(theme::GOLD),463.);
        p.paragraph(vec2(c.x,card.max.y-134.),Align::Center,&note,usize::MAX,icons);
    }

    fn draw_options(&self, p: &mut Painter, icons: &IconSet, rows: &[Row]) {
        let labels: Vec<_> = self.sections().iter().map(|s| s.label()).collect();
        draw_tabs(p, icons, rows[0].rect, &labels, self.section);
        rows[1..].iter().for_each(|r| self.draw_row(p, r, rows));
        let Some(row) = rows.get(self.menu.selected) else { return };
        let languages;
        let help = if row.item == Item::Language {
            languages = Lang::ALL.map(Lang::native_name).join("   ·   ");
            &languages
        } else if let Some(key) = row.item.help() {
            t(key)
        } else { return };
        let at = vec2(p.w * 0.5, rows[rows.len() - 1].rect.min.y - 19.0);
        let style = sans(18.0).color(theme::MIST).fit(p.fonts, help, 780.0);
        p.text(at, Align::Center, &style, help);
    }

    fn draw_value_row(&self, p: &mut Painter, row: &Row, glow: f32) {
        let (r, y) = (row.rect, row.rect.center().y);
        let (on, off) = (theme::GOLD.with_w(0.20 * glow), theme::GOLD.with_w(0.0));
        p.gradient(r, [on, off, off, on]);
        p.fading_line(
            vec2(r.min.x, r.max.y + 3.0),
            vec2(r.max.x, r.max.y + 3.0),
            1.0,
            theme::MIST.with_w(0.22),
        );
        p.star(
            vec2(r.min.x + 14.0, y),
            9.0 * ease_back(glow),
            0.0,
            theme::GOLD,
        );
        let color = theme::mix(theme::MIST, theme::IVORY, 0.4 + 0.6 * glow);
        let v = row.value_rect();
        let label =
            sans(22.0)
                .color(color)
                .fit(p.fonts, t(row.item.label()), v.min.x - r.min.x - 50.0);
        p.text(
            vec2(r.min.x + 34.0, y),
            Align::Left,
            &label,
            t(row.item.label()),
        );
        let text = self.value_text(row.item);
        if row.item.is_slider() {
            draw_slider(p, row.slider_track(), self.fraction(row.item), glow);
            p.text(
                vec2(v.max.x, y),
                Align::Right,
                &sans(19.0).color(color),
                &text,
            );
            return;
        }
        let style = sans(22.0)
            .color(color)
            .fit(p.fonts, &text, v.size().x - 80.0);
        p.text(vec2(v.center().x, y), Align::Center, &style, &text);
        for (side, x) in [(-1.0, v.min.x + 18.0), (1.0, v.max.x - 18.0)] {
            let tip = vec2(x + side * 5.0, y);
            let points = [
                tip + vec2(-side * 8.0, -8.0),
                tip,
                tip + vec2(-side * 8.0, 8.0),
            ];
            p.stroke(&points, false, 2.4, |_| {
                theme::mix(theme::MIST, theme::GOLD, glow)
            });
        }
    }

    fn draw_controls(&self, p: &mut Painter, icons: &IconSet, rows: &[Row]) {
        for r in rows {
            if r.item == Item::Tabs {
                draw_tabs(p, icons, r.rect, &TABS.map(|(_, label)| label), self.tab)
            } else {
                self.draw_row(p, r, rows)
            }
        }
        let icons = IconSet {
            device: TABS[self.tab].0,
            ..*icons
        };
        let panel = menu::page_panel(p.w, p.h);
        let (left, top) = (panel.min.x + 60.0, panel.min.y + 164.0);
        let width = (panel.size().x - 120.0) * 0.5;
        let minimal = self.settings.touch == TouchLayout::Minimal;
        let (list, pitch): (&[_], f32) = if icons.device == Device::Touch && minimal {
            (&CONTROLS_MINIMAL, 51.0)
        } else if icons.device == Device::Touch {
            (&CONTROLS[..CONTROLS.len() - 1], 40.0)
        } else {
            (&CONTROLS, 36.0)
        };
        let half = list.len().div_ceil(2);
        for (i, (icon, label)) in list.iter().enumerate() {
            let x = left + (i / half) as f32 * width;
            let y = top + (i % half) as f32 * pitch + pitch * 0.5;
            const ICONS: f32 = 146.0;
            let h = if icons.device == Device::Touch {
                40.0
            } else {
                32.0
            };
            // The numbers of both weapons, or the one button that swaps them.
            let shown: &[Icon] = match icon {
                Icon::Do(Action::SecondWeapon) if icons.device == Device::Touch => &[Icon::Do(Action::SwapWeapon)],
                Icon::Do(Action::SecondWeapon) => &[Icon::Do(Action::FirstWeapon), Icon::Do(Action::SecondWeapon)],
                _ => std::slice::from_ref(icon),
            };
            const GAP: f32 = 6.0;
            let wide = shown.iter().map(|i| icons.width(p.fonts, *i, h) + GAP).sum::<f32>() - GAP;
            let mut from = x + (ICONS - wide) * 0.5;
            for i in shown {
                icons.draw(p, *i, vec2(from, y), h);
                from += icons.width(p.fonts, *i, h) + GAP;
            }
            let label = match (*icon, icons.device) {
                (Icon::Do(Action::Sprint), Device::Touch) => "ui.controls.touch_sprint",
                (Icon::Do(Action::Walk), Device::Gamepad | Device::Touch) => "ui.controls.gentle",
                (Icon::Do(Action::Crouch), Device::Gamepad) => "ui.controls.toggle_crouch",
                (Icon::Do(Action::Map), Device::Gamepad) => "ui.controls.pad_map",
                _ => label,
            };
            let style = sans(20.0).fit(p.fonts, t(label), width - ICONS - 24.0);
            p.text(vec2(x + ICONS + 14.0, y), Align::Left, &style, t(label));
            if i % half + 1 < half {
                let line_y = y + pitch * 0.5;
                p.fading_line(
                    vec2(x + 8.0, line_y),
                    vec2(x + width - 16.0, line_y),
                    1.0,
                    theme::MIST.with_w(0.2),
                );
            }
        }
    }

    fn draw_dead(&self, p: &mut Painter, show: f32) {
        backdrop(p, 0.55 * show);
        let c = vec2(p.w * 0.5, p.h * 0.5 - 70.0);
        let settle = ease_out(ramp(self.age, 0.0, 1.4));
        let reach = 0.8 + 0.2 * settle;
        p.glow(
            c + vec2(0.0, 50.0),
            vec2(700.0, 300.0) * reach,
            theme::DANGER.with_w(0.13 * settle),
        );
        p.glow(
            c + vec2(0.0, 50.0),
            vec2(420.0, 60.0) * reach,
            theme::GOLD.with_w(0.22 * settle),
        );
        p.with_alpha(settle, |p| {
            let title = display(54.0)
                .tracking(0.10 + 0.10 * settle)
                .shadow(0.8)
                .fit(p.fonts, t("ui.dead.title"), p.w - 160.0);
            p.text(c, Align::Center, &title, t("ui.dead.title"));
            logo::rule(p, c + vec2(0.0, 50.0), 460.0, ramp(self.age, 0.3, 1.0));
            let icons = IconSet {
                bindings: &self.bindings,
                device: Device::KeyboardMouse,
                pad: Default::default(),
                minimal: false,
            };
            let text = Paragraph::balanced(
                p.fonts,
                &icons,
                t("ui.dead.text"),
                sans(21.0).color(theme::MIST),
                560.0,
            );
            p.paragraph(
                c + vec2(0.0, 72.0),
                Align::Center,
                &text,
                usize::MAX,
                &icons,
            );
        });
        let rows = self.rows(p.w, p.h);
        p.with_alpha(ramp(self.age, DEAD_DELAY, 0.6), |p| {
            rows.iter().for_each(|r| self.draw_row(p, r, &rows));
            // A line that closes in on its middle as the time runs out.
            let left = 1.0 - ramp(self.revive, 0.0, REVIVE);
            if self.menu.selected == 0 {
                let c = vec2(p.w * 0.5, rows.last().map_or(p.h, |r| r.rect.max.y) + 34.0);
                let text = sans(18.0).color(theme::MIST).fit(p.fonts, t("ui.dead.wait"), p.w - 120.0);
                p.text(c, Align::Center, &text, t("ui.dead.wait"));
                let half = vec2(130.0 * left, 0.0);
                p.stroke(&[c + vec2(0.0, 18.0) - half, c + vec2(0.0, 18.0) + half], false, 2.0, |_| theme::GOLD);
            }
        });
    }

    /// When and where a chapter begins.
    pub(super) fn draw_card(&self, p: &mut Painter, t: f32) {
        let [when, name] = self.chapter.card();
        let show = ease_in_out(ramp(t, 0.3, 0.9)) * (1.0 - ramp(t, CARD - 1.0, 0.8));
        let c = vec2(p.w * 0.5, p.h * 0.5 - 24.0);
        p.with_alpha(show, |p| {
            let style = sans(24.0).color(theme::MIST).tracking(0.12).fit(p.fonts, crate::i18n::t(when), p.w - 160.0);
            p.text(c - vec2(0.0, 44.0), Align::Center, &style, crate::i18n::t(when));
            let style = display(56.0).color(theme::GOLD_BRIGHT).tracking(0.06 + 0.02 * t).shadow(0.8);
            let style = style.fit(p.fonts, crate::i18n::t(name), p.w - 160.0);
            p.text(c + vec2(0.0, 14.0), Align::Center, &style, crate::i18n::t(name));
            logo::rule(p, c + vec2(0.0, 66.0), 520.0, ramp(t, 0.5, 1.2));
        });
    }

    fn draw_ending(&self, p: &mut Painter, view: &View, icons: &IconSet) {
        let [title_key, text_key] = self.chapter.ending();
        let show = ease_in_out(ramp(self.age, 0.4, 1.2));
        let (dark, clear) = (theme::ABYSS.with_w(0.8 * show), theme::ABYSS.with_w(0.0));
        p.gradient(Rect::new(0.0, 0.0, p.w, 230.0), [dark, dark, clear, clear]);
        p.gradient(
            Rect::new(0.0, p.h - 200.0, p.w, 200.0),
            [clear, clear, dark, dark],
        );
        let c = vec2(p.w * 0.5, 74.0);
        p.with_alpha(show, |p| {
            let title = display(42.0)
                .color(theme::GOLD_BRIGHT)
                .tracking(0.08)
                .shadow(0.8);
            let title = title.fit(p.fonts, t(title_key), p.w - 120.0);
            p.text(c, Align::Center, &title, t(title_key));
            logo::rule(p, c + vec2(0.0, 40.0), 620.0, ramp(self.age, 0.8, 1.2));
            let sub = sans(20.0)
                .shadow(0.8)
                .fit(p.fonts, t(text_key), p.w - 120.0);
            p.text(
                c + vec2(0.0, 72.0),
                Align::Center,
                &sub,
                t(text_key),
            );
        });
        let width = ((p.w - 60.0) * 0.36).min(400.0);
        let card = |x: f32| Rect::new(x, 172.0, width, 440.0);
        let margin = super::touch::safe_margin(p.w) + 14.0;
        let slide = |t: f32| ease_out(ramp(self.age, t, 0.8));
        let left = slide(1.4);
        p.with_alpha(left, |p| {
            p.with_offset(vec2((left - 1.0) * 40.0, 0.0), |p| {
                self.draw_stats(p, card(margin), view)
            });
        });
        let right = slide(2.0);
        p.with_alpha(right, |p| {
            p.with_offset(vec2((1.0 - right) * 40.0, 0.0), |p| {
                let r = card(p.w - margin - width);
                panel(p, r);
                p.text(
                    vec2(r.center().x, r.min.y + 36.0),
                    Align::Center,
                    &display(25.0).color(theme::GOLD),
                    t("ui.menu.credits"),
                );
                draw_credits(
                    p,
                    icons,
                    Rect {
                        min: r.min + vec2(24.0, 62.0),
                        max: r.max - vec2(24.0, 18.0),
                    },
                    16.0,
                );
            });
        });
        let rows = self.rows(p.w, p.h);
        p.with_alpha(ramp(self.age, ENDING_DELAY, 0.8), |p| {
            rows.iter().for_each(|r| self.draw_row(p, r, &rows))
        });
    }

    fn draw_stats(&self, p: &mut Painter, mut r: Rect, view: &View) {
        // Numbers count up while the card settles.
        let count = ease_out(ramp(self.age, 1.8, 1.8));
        let whole = |v: u32| ((v as f32 * count).round() as u32).to_string();
        let mut lines = vec![
            (
                "ui.stats.secrets",
                format!("{}/{}", whole(view.hud.secrets), view.hud.secrets_total),
            ),
            ("ui.stats.gems", whole(view.hud.gems)),
        ];
        if let Some(s) = self.stats {
            let accuracy = s.hits as f32 / s.shots.max(1) as f32 * 100.0;
            lines.insert(0, ("ui.stats.time", play_time(s.seconds * count)));
            lines.push(("ui.stats.kills", whole(s.kills)));
            lines.push((
                "ui.stats.accuracy",
                tf("ui.percent", &[("n", &whole(accuracy.min(100.0) as u32))]),
            ));
            lines.push(("ui.stats.deaths", whole(s.deaths)));
        }
        const PITCH: f32 = 56.0;
        r.max.y = r.max.y.min(r.min.y + 104.0 + lines.len() as f32 * PITCH);
        panel(p, r);
        p.text(
            vec2(r.center().x, r.min.y + 36.0),
            Align::Center,
            &display(25.0).color(theme::GOLD),
            t("ui.stats.title"),
        );
        for (i, (label, value)) in lines.iter().enumerate() {
            let y = r.min.y + 94.0 + i as f32 * PITCH;
            let value_style = display(26.0).color(theme::GOLD_BRIGHT);
            let used = p.fonts.width(&value_style, value);
            let label_style =
                sans(19.0)
                    .color(theme::MIST)
                    .fit(p.fonts, t(label), r.size().x - used - 68.0);
            p.text(vec2(r.min.x + 28.0, y), Align::Left, &label_style, t(label));
            p.text(vec2(r.max.x - 28.0, y), Align::Right, &value_style, value);
            if i + 1 < lines.len() {
                let line_y = y + PITCH * 0.5;
                p.fading_line(
                    vec2(r.min.x + 20.0, line_y),
                    vec2(r.max.x - 20.0, line_y),
                    1.0,
                    theme::MIST.with_w(0.25),
                );
            }
        }
    }
}

/// Darkens the left side of the screen, fading towards `width`.
fn side_shade(p: &mut Painter, width: f32, alpha: f32) {
    const STEPS: usize = 8;
    // Eased in steps: a plain linear gradient shows where it ends.
    let at = |i: usize| theme::ABYSS.with_w(alpha * ease_in_out(1.0 - i as f32 / STEPS as f32));
    let step = width / STEPS as f32;
    for i in 0..STEPS {
        let (a, b) = (at(i), at(i + 1));
        p.gradient(Rect::new(i as f32 * step, 0.0, step, p.h), [a, b, b, a]);
    }
}
/// Soft shadow behind a column of buttons.
fn shade_rows(p: &mut Painter, rows: &[Row], alpha: f32) {
    if let (Some(a), Some(b)) = (rows.first(), rows.last()) {
        let (c, h) = ((a.rect.min + b.rect.max) * 0.5, b.rect.max.y - a.rect.min.y);
        p.glow(
            c,
            vec2(a.rect.size().x * 0.95, h * 0.95),
            theme::ABYSS.with_w(0.6 * alpha),
        );
    }
}

fn backdrop(p: &mut Painter, alpha: f32) {
    let r = Rect::new(0.0, 0.0, p.w, p.h);
    p.rect(r, theme::ABYSS.with_w(alpha));
}

/// Translucent dark blue card with a thin double gold frame and stars on its axis.
pub fn panel(p: &mut Painter, r: Rect) {
    p.glow(
        r.center(),
        r.size() * vec2(0.72, 0.78),
        theme::ABYSS.with_w(0.55),
    );
    let (top, bottom) = (theme::mix(theme::NIGHT, theme::MIST, 0.07), theme::ABYSS);
    p.rounded(r, 14.0, |v| {
        theme::mix(top, bottom, (v.y - r.min.y) / r.size().y).with_w(0.955)
    });
    p.rounded_outline(r, 14.0, 1.4, theme::GOLD.with_w(0.75));
    p.rounded_outline(r.grow(-7.0), 9.0, 1.0, theme::GOLD.with_w(0.28));
    for (side, y) in [(-1.0, r.min.y), (1.0, r.max.y)] {
        let c = vec2(r.center().x, y);
        p.star(c, 12.0, 0.0, theme::GOLD);
        for x in [-1.0, 1.0] {
            p.diamond(c + vec2(x * 22.0, side * 0.0), 3.6, theme::GOLD);
        }
    }
}

fn heading(p: &mut Painter, c: Vec2, key: &str, max: f32, age: f32) {
    let style = display(40.0).tracking(0.10).fit(p.fonts, t(key), max);
    p.text(c, Align::Center, &style, t(key));
    logo::rule(p, c + vec2(0.0, 32.0), max, ramp(age, 0.05, 0.5));
}

/// Tabs across the page, between the buttons that turn it.
fn draw_tabs(p: &mut Painter, icons: &IconSet, r: Rect, labels: &[&str], active: usize) {
    let width = r.size().x / labels.len() as f32;
    p.fading_line(vec2(r.min.x, r.max.y), r.max, 1.2, theme::GOLD.with_w(0.6));
    for (i, label) in labels.iter().enumerate() {
        let c = vec2(r.min.x + (i as f32 + 0.5) * width, r.center().y);
        let color = if i == active {
            theme::GOLD_BRIGHT
        } else {
            theme::MIST.with_w(0.75)
        };
        if i == active {
            p.glow(
                vec2(c.x, r.max.y),
                vec2(width * 0.55, 26.0),
                theme::GOLD.with_w(0.35),
            );
            p.star(vec2(c.x, r.max.y), 9.0, 0.0, theme::GOLD);
        }
        let style = display(21.0)
            .color(color)
            .fit(p.fonts, t(label), width - 24.0);
        p.text(c, Align::Center, &style, t(label));
    }
    if icons.device == Device::Gamepad {
        let y = r.center().y;
        for (action, middle) in [(Action::PrevTab, r.min.x), (Action::NextTab, r.max.x)] {
            let (icon, h) = (Icon::Do(action), 28.0);
            let left = middle - icons.width(p.fonts, icon, h) * 0.5;
            icons.draw(p, icon, vec2(left, y), h);
        }
    }
}

fn draw_button(p: &mut Painter, row: &Row, glow: f32, time: f32, label: &str) {
    let (r, c) = (row.rect, row.rect.center());
    if glow > 0.01 {
        let band = Rect::centered(c, r.size().x, r.size().y - 8.0);
        let (solid, clear) = (theme::GOLD.with_w(0.24 * glow), theme::GOLD.with_w(0.0));
        p.gradient(
            Rect {
                max: vec2(c.x, band.max.y),
                ..band
            },
            [clear, solid, solid, clear],
        );
        p.gradient(
            Rect {
                min: vec2(c.x, band.min.y),
                ..band
            },
            [solid, clear, clear, solid],
        );
        for y in [band.min.y, band.max.y] {
            p.fading_line(
                vec2(band.min.x, y),
                vec2(band.max.x, y),
                1.3,
                theme::GOLD.with_w(0.9 * glow),
            );
        }
    }
    let color = theme::mix(theme::IVORY.with_w(0.955), theme::GOLD_BRIGHT, glow);
    let style = display(27.0).color(color).tracking(0.05).shadow(0.6).fit(
        p.fonts,
        label,
        r.size().x - 84.0,
    );
    p.text(c, Align::Center, &style, label);
    let reach = p.fonts.width(&style, label) * 0.5 + 24.0;
    let beat = 1.0 + 0.10 * (time * 3.0).sin();
    for side in [-1.0, 1.0] {
        p.star(
            c + vec2(side * reach, 0.0),
            9.0 * ease_back(glow) * beat,
            0.0,
            theme::GOLD.with_w(glow),
        );
    }
}

fn draw_slider(p: &mut Painter, track: Rect, value: f32, glow: f32) {
    let y = track.center().y;
    let x = track.min.x + track.size().x * value.clamp(0.0, 1.0);
    let bar = |from: f32, to: f32, h: f32| Rect::new(from, y - h * 0.5, to - from, h);
    p.rounded(bar(track.min.x, track.max.x, 6.0), 3.0, |_| {
        theme::MIST.with_w(0.26)
    });
    if value > 0.01 {
        let start = track.min.x;
        p.rounded(bar(start, x, 6.0), 3.0, |v| {
            theme::mix(
                theme::GOLD_DEEP,
                theme::GOLD_BRIGHT,
                (v.x - start) / track.size().x,
            )
        });
    }
    p.glow(
        vec2(x, y),
        Vec2::splat(24.0),
        theme::GOLD.with_w(0.2 + 0.35 * glow),
    );
    p.star(vec2(x, y), 14.0 + 2.0 * glow, 0.0, theme::GOLD_BRIGHT);
}

/// Objective and collectables on the right side of the pause screen.
fn draw_journal(p: &mut Painter, view: &View, icons: &IconSet) {
    let width = (p.w * 0.36).clamp(330.0, 430.0);
    let hud = &view.hud;
    let objective = if hud.objective.is_empty() {
        "ui.pause.no_objective"
    } else {
        hud.objective
    };
    let text = Paragraph::new(p.fonts, icons, t(objective), sans(21.0), width - 68.0);
    let height = 236.0 + text.height();
    let right = p.w - super::touch::safe_margin(p.w) - 44.0;
    let r = Rect::new(right - width, p.h * 0.5 - height * 0.5, width, height);
    panel(p, r);
    let label = display(19.0).color(theme::GOLD).tracking(0.12);
    p.text(
        vec2(r.min.x + 34.0, r.min.y + 42.0),
        Align::Left,
        &label,
        t("ui.hud.objective"),
    );
    p.paragraph(
        vec2(r.min.x + 34.0, r.min.y + 62.0),
        Align::Left,
        &text,
        usize::MAX,
        icons,
    );
    let y = r.min.y + 62.0 + text.height() + 26.0;
    p.fading_line(
        vec2(r.min.x + 20.0, y),
        vec2(r.max.x - 20.0, y),
        1.2,
        theme::GOLD.with_w(0.6),
    );
    type Draw = fn(&mut Painter, Vec2, f32);
    let medkit: Draw = |p, c, r| icons::medkit(p, c, r, true);
    let counters: [(Draw, String, &str); 3] = [
        (medkit, hud.medkits.to_string(), "ui.pause.medkits"),
        (icons::gem, hud.gems.to_string(), "ui.stats.gems"),
        (
            icons::secret,
            format!("{}/{}", hud.secrets, hud.secrets_total),
            "ui.stats.secrets",
        ),
    ];
    let column = (r.size().x - 40.0) / counters.len() as f32;
    for (i, (icon, value, name)) in counters.iter().enumerate() {
        let c = vec2(r.min.x + 20.0 + (i as f32 + 0.5) * column, y + 42.0);
        icon(p, c, 17.0);
        p.text(c + vec2(0.0, 38.0), Align::Center, &display(24.0), value);
        let style = sans(16.0)
            .color(theme::MIST)
            .fit(p.fonts, t(name), column - 12.0);
        p.text(c + vec2(0.0, 64.0), Align::Center, &style, t(name));
    }
}

/// Shrinks the text until it fits in `r`.
pub(super) fn draw_credits(p: &mut Painter, icons: &IconSet, r: Rect, size: f32) {
    let blocks: Vec<_> = CREDITS
        .iter()
        .map(|(head, body)| {
            (
                *head,
                Paragraph::balanced(p.fonts, icons, t(body), sans(size), r.size().x),
            )
        })
        .collect();
    let head_h = size * 1.7;
    let used: f32 = blocks.iter().map(|(_, b)| b.height() + head_h).sum();
    let breathing = size * 0.7 * (blocks.len() - 1) as f32;
    if used + breathing > r.size().y && size > 11.0 {
        return draw_credits(p, icons, r, size - 0.5);
    }
    let gap = ((r.size().y - used) / blocks.len() as f32).min(size * 1.4);
    let mut y = r.min.y + (r.size().y - used - gap * (blocks.len() - 1) as f32) * 0.5;
    for (head, body) in &blocks {
        let style = display(size * 1.08).color(theme::GOLD).tracking(0.1);
        p.text(
            vec2(r.center().x, y + head_h * 0.45),
            Align::Center,
            &style,
            t(head),
        );
        p.paragraph(
            vec2(r.center().x, y + head_h),
            Align::Center,
            body,
            usize::MAX,
            icons,
        );
        y += head_h + body.height() + gap;
    }
}

/// Which control selects and which goes back; fingers do not need to be told.
fn draw_footer(p: &mut Painter, icons: &IconSet) {
    if icons.device == Device::Touch {
        return;
    }
    let style = sans(17.0).color(theme::MIST).shadow(0.7);
    let text = Paragraph::new(p.fonts, icons, t("ui.footer"), style, p.w);
    let at = vec2(p.w - super::touch::safe_margin(p.w) - 12.0, p.h - 34.0);
    p.paragraph(at, Align::Right, &text, usize::MAX, icons);
}
