//! A visit can remember the page Kaia left open without advancing the campaign.
use super::expeditions::{sun_ids, suns};
use super::{Settings, Ui};
use crate::{chapter::Chapter, world::level::home::{DUMMIES, NESTS, PAINTS, Stain, Visit}};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Album {
    pub curios: u16,
    pub bookmark: u8,
    /// The best flight behind the swallow, and the best round with the painters, splashes included.
    pub flight_ticks: Option<u32>,
    pub paint_ticks: Option<u32>,
    /// How many of her thoughts on the lounger she has had.
    pub mused: u16,
    /// The same in bed. And she has slept since her last expedition: the next one starts with one more medkit.
    pub dozed: u16,
    pub rested: bool,
    /// What she says next when she has woken up.
    dreams: u16,
    #[serde(skip)]
    woke: bool,
    pub targets: u8,
    pub punches: u16,
    /// A suspended visit always resumes at the dry table.
    left: Option<u64>,
    /// She has been told that the house is open.
    welcomed: bool,
    /// Pieces she has already seen in the gallery.
    shown: u16,
}

impl Settings {
    /// The scene behind the title: where "Continue" leads.
    pub(crate) fn first_chapter(&self, now: u64) -> Chapter {
        if self.recent_home(now) || self.passport.on_map && self.passport.unlocked() {
            return Chapter::Home;
        }
        self.run.as_ref().map(|r| r.chapter).unwrap_or_default()
    }
    pub(crate) fn recent_home(&self, now: u64) -> bool {
        self.passport.unlocked() && self.home.left.is_some_and(|t| now.saturating_sub(t) < 3600)
    }
}

impl Ui {
    /// What is new since her last visit, told once.
    pub(crate) fn welcome(&mut self) {
        if !self.settings.passport.unlocked() {
            return;
        }
        let pieces = self.settings.visit().display;
        let home = &mut self.settings.home;
        let fresh = pieces & !home.shown != 0;
        let first = !home.welcomed;
        if !first && !fresh {
            return;
        }
        (home.welcomed, home.shown) = (true, home.shown | pieces);
        self.save();
        let piece = fresh.then_some(("home.newpiece", 4.5));
        if first {
            self.house.note = Some(("home.welcome", 6.5));
            self.house.next = piece;
        } else {
            self.house.note = piece;
        }
    }
    pub(crate) fn mark_home(&mut self, left: Option<u64>) {
        if self.settings.home.left != left {
            self.settings.home.left = left;
            self.save()
        }
    }
}

impl Settings {
    pub(crate) fn visit(&self) -> Visit {
        let mut v = Visit {
            found: self.home.curios,
            bookmark: self.home.bookmark,
            ..Default::default()
        };
        for (i, c) in Chapter::ALL.into_iter().enumerate() {
            if self.has_relic(c) {
                v.display |= 1 << i;
            }
            v.slots[i] = sun_ids(c).len() as u8;
            v.suns[i] = self.sun_mask(c);
        }
        v
    }
}

// The notebook shares the pause menu's keyboard, gamepad and touch focus.
use super::{
    Screen, UiAction, View,
    icons::{Icon, IconSet},
    menu::{Item, Row},
    paint::{Painter, Rect},
    text::{Align, Paragraph, display, sans},
    theme::{self, AETHER, GOLD, IVORY, MIST, NIGHT},
};
use crate::{i18n::t, input::Action, types::*};
use std::f32::consts::PI;

const NOTES: [(&str, &str); 4] = [
    ("home.book1.title", "home.book1"),
    ("home.book2.title", "home.book2"),
    ("home.book3.title", "home.book3"),
    ("home.book4.title", "home.book4"),
];

const TRINKETS: [(&str, &str, &str); 6] = [
    ("home.boat", "home.boat.note", "home.boat.clue"),
    ("home.glass", "home.glass.note", "home.glass.clue"),
    ("home.button", "home.button.note", "home.button.clue"),
    ("home.brooch", "home.brooch.note", "home.brooch.clue"),
    ("home.kite", "home.kite.note", "home.kite.clue"),
    ("home.flower", "home.flower.note", "home.flower.clue"),
];

/// One per chapter, in the order of `Chapter::ALL`.
const MEMORIES: [&str; 12] = [
    "say.rest_0",
    "say.rest_1",
    "say.rest_2",
    "say.rest_3",
    "say.rest_4",
    "say.rest_5",
    "say.rest_6",
    "say.rest_7",
    "say.rest_8",
    "say.rest_9",
    "say.rest_10",
    "say.rest_11",
];

const LABELS: [(&str, &str); 12] = [
    ("destination.00.relic", "home.piece0"),
    ("destination.court.relic", "home.piece1"),
    ("destination.02.relic", "home.piece2"),
    ("destination.03.relic", "home.piece3"),
    ("destination.01.relic", "home.piece4"),
    ("destination.04.relic", "home.piece5"),
    ("destination.10.relic", "home.piece6"),
    ("destination.06.relic", "home.piece7"),
    ("destination.08.relic", "home.piece8"),
    ("destination.09.relic", "home.piece9"),
    ("destination.05.relic", "home.piece10"),
    ("destination.07.relic", "home.piece11"),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Panel {
    Case(usize),
    Book,
    Sill(usize),
}

#[derive(Default)]
pub(crate) struct Overlay {
    pub panel: Option<Panel>,
    pub turn: i32,
    pub note: Option<(&'static str, f32)>,
    /// Follows the note.
    pub next: Option<(&'static str, f32)>,
    pub clock: Option<(u32, usize)>,
    pub score: Option<u8>,
    pub fists: Option<u16>,
    /// Time, dummies down and splashes on her.
    pub paint: Option<(u32, u8, u8)>,
    pub stains: Vec<Stain>,
    /// Darkness while she sleeps, 0..1, and whether she would turn over or go to sleep.
    pub night: f32,
    pub abed: bool,
}

fn paper(w: f32, h: f32) -> Rect {
    let width = (w * 0.432).clamp(432., 552.);
    let x = (w * 0.5 + 142.).min(w - width - 38.);
    Rect::new(x, h * 0.5 - 289., width, 552.)
}

fn pair(p: &mut Painter, c: Vec2, text: &str, value: &str, w: f32) {
    p.text(
        c - vec2(w * 0.5, 0.),
        Align::Left,
        &sans(19.).color(MIST).fit(p.fonts, text, w * 0.592),
        text,
    );
    p.text(
        c + vec2(w * 0.5, 0.),
        Align::Right,
        &sans(21.).color(IVORY).fit(p.fonts, value, w * 0.37),
        value,
    );
}

pub(crate) fn elapsed(n: u32) -> String {
    format!("{}:{:02}.{:02}", n / 3600, n / 60 % 60, (n % 60) * 100 / 60)
}

impl Ui {
    pub(crate) fn keep_curio(&mut self, k: usize) {
        self.settings.home.curios |= 1 << k;
        self.note_at_home(TRINKETS[k].0);
        self.save()
    }
    pub(crate) fn punch(&mut self) {
        // The next normal save (leave, suspension) includes this tally.
        self.settings.home.punches = self.settings.home.punches.saturating_add(1)
    }

    pub(crate) fn range_record(&mut self, n: u8) {
        if n > self.settings.home.targets {
            self.settings.home.targets = n;
            self.save()
        }
    }

    pub(crate) fn finish_lap(&mut self, ticks: u32) {
        let record = &mut self.settings.home.flight_ticks;
        if record.is_none_or(|best| ticks < best) {
            *record = Some(ticks);
            self.save();
            self.note_at_home("home.faster");
        } else {
            self.note_at_home("home.round");
        }
    }

    pub(crate) fn finish_paint(&mut self, ticks: u32, clean: bool) {
        let record = &mut self.settings.home.paint_ticks;
        let best = record.is_none_or(|best| ticks < best);
        if best {
            *record = Some(ticks);
            self.save();
        }
        self.note_at_home(if clean {
            "home.spotless"
        } else if best {
            "home.paintbest"
        } else {
            "home.painted"
        });
    }

    /// What crosses her mind on a lounger: first whatever is new, then the rest in turn.
    pub(crate) fn next_thought(&mut self) -> &'static str {
        let s = &self.settings;
        let mut all: Vec<&'static str> = vec!["say.rest_sun", "say.rest_feet"];
        for (c, key) in Chapter::ALL.into_iter().zip(MEMORIES) {
            if s.has_relic(c) {
                all.push(key)
            }
        }
        all.push("say.rest_clouds");
        let n = s.home.curios.count_ones() as usize;
        all.push(match n {
            0 => "say.rest_tidy",
            n if n < NESTS.len() => "say.rest_curios",
            _ => "say.rest_allcurios",
        });
        all.push(if s.home.flight_ticks.is_some() { "say.rest_swallow_done" } else { "say.rest_swallow" });
        all.push(if s.home.paint_ticks.is_some() { "say.rest_paint_done" } else { "say.rest_paint" });
        all.push("say.rest_nap");
        if Chapter::ALL.into_iter().all(|c| s.has_relic(c)) {
            all.push("say.rest_all")
        }
        let key = all[self.settings.home.mused as usize % all.len()];
        // Saved along with whatever is saved next.
        self.settings.home.mused = self.settings.home.mused.wrapping_add(1);
        key
    }

    /// She has slept until she woke up by herself.
    pub(crate) fn slept(&mut self) {
        let home = &mut self.settings.home;
        let first = !home.rested;
        (home.rested, home.woke) = (true, true);
        self.save();
        if first {
            self.house.note = Some(("home.rested", 5.));
        }
    }
    /// True once after a good sleep.
    pub(crate) fn spend_rest(&mut self) -> bool {
        std::mem::take(&mut self.settings.home.rested)
    }
    /// In bed she thinks of the house, of her fox, and of what she has brought home.
    pub(crate) fn next_bedtime_thought(&mut self) -> &'static str {
        const DREAMS: [&str; 4] = ["say.bed_wake0", "say.bed_wake1", "say.bed_wake2", "say.bed_wake3"];
        let s = &self.settings;
        let finds = Chapter::ALL.into_iter().filter(|c| s.has_relic(*c)).count();
        let mut all = vec!["say.bed_pillow", "say.bed_fox", "say.bed_ceiling", "say.bed_book"];
        if finds > 1 {
            all.extend(["say.bed_finds", "say.bed_quilt"])
        }
        all.extend(["say.bed_mill", "say.bed_stairs"]);
        if s.has_relic(Chapter::Harbour) {
            all.push("say.bed_sea")
        }
        all.extend(["say.bed_mother", "say.bed_tidy"]);
        if s.home.flight_ticks.is_some() {
            all.push("say.bed_swallow")
        }
        if finds == Chapter::ALL.len() {
            all.push("say.bed_all")
        }
        all.push("say.bed_five");
        let home = &mut self.settings.home;
        // Saved along with whatever is saved next.
        if std::mem::take(&mut home.woke) {
            home.dreams = home.dreams.wrapping_add(1);
            return DREAMS[(home.dreams as usize + 3) % DREAMS.len()];
        }
        home.dozed = home.dozed.wrapping_add(1);
        all[(home.dozed as usize + all.len() - 1) % all.len()]
    }

    pub(crate) fn visit_panel(&mut self, panel: Panel) {
        self.house.panel = Some(panel);
        self.house.turn = 0;
        (self.returning, self.starting_over) = (false, false);
        self.card = None;
        self.screen = Screen::Pause;
        self.entered(Screen::Pause);
    }

    pub(crate) fn note_at_home(&mut self, key: &'static str) {
        self.house.note = Some((key, 2.61));
    }

    pub(super) fn home_rows(&self, panel: Panel, w: f32, h: f32) -> Vec<Row> {
        let r = paper(w, h);
        let mut items = vec![];
        match panel {
            Panel::Case(k) => {
                items.push(Item::Browse);
                if self.settings.has_relic(Chapter::ALL[k]) {
                    items.push(Item::TurnPiece)
                }
            }
            Panel::Sill(_) => items.push(Item::Browse),
            Panel::Book => items.extend([Item::Browse, Item::Language]),
        }
        items.push(Item::Back);
        let start = r.max.y - 21. - items.len() as f32 * 54.;
        items
            .into_iter()
            .enumerate()
            .map(|(i, item)| {
                let c = vec2(r.center().x, start + 54. * i as f32 + 27.);
                Row {
                    item,
                    rect: Rect::centered(c, r.size().x - 53., 51.),
                }
            })
            .collect()
    }

    pub(super) fn home_adjust(&mut self, item: Item, step: i32, out: &mut Vec<UiAction>) -> bool {
        let Some(v) = self.house.panel else {
            return false;
        };
        let offset = |k: usize, n: usize| (k as i32 + step).rem_euclid(n as i32) as usize;
        match (item, v) {
            (Item::TurnPiece, Panel::Case(_)) => {
                self.house.turn = (self.house.turn + step).rem_euclid(8)
            }
            (Item::Browse, Panel::Case(k)) => {
                self.house.panel = Some(Panel::Case(offset(k, Chapter::ALL.len())));
                self.house.turn = 0;
            }
            (Item::Browse, Panel::Sill(k)) => {
                self.house.panel = Some(Panel::Sill(offset(k, TRINKETS.len())));
            }
            (Item::Browse, Panel::Book) => {
                self.settings.home.bookmark =
                    offset(self.settings.home.bookmark as usize, NOTES.len()) as u8;
                self.save();
            }
            (Item::Language, Panel::Book) => {
                let changed = self.adjust(item, step, out);
                if changed {
                    self.save()
                }
                return changed;
            }
            _ => return false,
        }
        true
    }

    pub(crate) fn home_turn(&self) -> f32 {
        self.house.turn as f32 * PI * 0.25
    }

    pub(super) fn draw_home_play(&self, p: &mut Painter, view: &View, icons: &IconSet) {
        self.draw_stains(p);
        self.hud
            .draw_at_home(p, &view.hud, icons, view.touch.layout);
        let label = if let Some((ticks, down, hits)) = self.house.paint {
            Some(format!("{}   ·   {} / {}   ·   {} {}", elapsed(ticks), down, DUMMIES, t("home.stains"), hits))
        } else if let Some((ticks, k)) = self.house.clock {
            Some(format!(
                "{}   ·   {}  /  {}",
                elapsed(ticks),
                k,
                crate::world::level::home::STAGES
            ))
        } else if let Some(n) = self.house.score {
            Some(format!("{}   ·   {}  /  5", t("home.targets"), n))
        } else {
            self.house
                .fists
                .map(|n| format!("{}   ·   {}", t("home.gloves"), n))
        };
        if self.house.abed && !icons.minimal {
            // Below the button that turns her over.
            let (at, side) = if icons.device == Device::Touch {
                (view.touch.layout.prompt_corner(p.w) - vec2(0., 168.), Align::Right)
            } else {
                (vec2(p.w * 0.5 + 132., p.h * 0.5 + 96.), Align::Left)
            };
            for (k, (action, key)) in [(Action::Crouch, "home.sleep"), (Action::Jump, "home.getup")].into_iter().enumerate() {
                super::hud::pill(p, Some((icons, Icon::Do(action))), t(key), (at + Vec2::Y * (56. * k as f32), side), (380., 48.));
            }
        }
        // A lesson goes above them.
        let down = if self.hints.showing() { 104. } else { 0. };
        for (label, y) in [
            (label, 49. + down),
            (self.house.note.map(|(s, _)| t(s).to_string()), 104. + down),
        ] {
            if let Some(s) = label {
                let style = sans(21.).color(IVORY).fit(p.fonts, &s, p.w * 0.55);
                let c = vec2(p.w * 0.5, y);
                let width = p.fonts.width(&style, &s) + 65.;
                p.rounded(Rect::centered(c, width, 43.), 15., |_| NIGHT.with_w(0.867));
                p.star(c - vec2(width * 0.5 - 16., 0.), 6., 0., GOLD);
                p.text(c, Align::Center, &style, &s);
            }
        }
    }
    /// Paint on the lens: it lands at once, sags a little and dries away.
    fn draw_stains(&self, p: &mut Painter) {
        for (j, s) in self.house.stains.iter().enumerate() {
            let grow = 1. - 0.8 * (-s.age * 30.).exp();
            let fade = ((Stain::LIFE - s.age) / 1.5).clamp(0., 1.);
            let r = 78. * s.size * grow;
            let c = vec2(p.w * (0.5 + 0.46 * s.at.x), p.h * (0.5 + 0.46 * s.at.y) + 22. * (s.age * 0.8).min(1.));
            let color = PAINTS[s.paint].extend(0.88 * fade);
            let wob = |a: f32, k: f32| 1. + 0.2 * (a * 3. + k).sin() + 0.13 * (a * 7. + k * 2.3).sin();
            let seed = j as f32 * 2.1 + s.at.x * 9.;
            let edge: Vec<_> = (0..30)
                .map(|k| {
                    let a = k as f32 / 30. * PI * 2.;
                    c + Vec2::from_angle(a) * r * wob(a, seed)
                })
                .collect();
            p.fill(&edge, color);
            for k in 0..6 {
                let a = seed + k as f32 * 1.13;
                let far = r * (1.45 + 0.35 * (a * 5.).sin());
                p.disc(c + Vec2::from_angle(a) * far, r * (0.11 + 0.06 * (a * 3.).cos()), color);
            }
            // A wet glint and a run of paint below it.
            let run = r * (0.5 + 0.9 * (s.age * 0.7).min(1.));
            p.capsule(c, c + vec2(r * 0.25, r * 0.55 + run), r * 0.17, color);
            p.disc(c + vec2(-r * 0.32, -r * 0.34), r * 0.13, Vec4::ONE.with_w(0.45 * fade));
        }
    }
    pub(super) fn draw_home_record(&self, p: &mut Painter) {
        let a = &self.settings.home;
        let r = paper(p.w, p.h);
        let c = r.center();
        let width = r.size().x - 94.;
        super::screens::panel(p, r);
        let title = t("home.log");
        p.text(
            c - vec2(0., 201.),
            Align::Center,
            &display(36.).color(GOLD).fit(p.fonts, title, width),
            title,
        );
        let n = Chapter::ALL
            .iter()
            .filter(|c| self.settings.has_relic(**c))
            .count();
        let entries = [
            ("home.pieces", format!("{n} / 12")),
            (
                "home.curios",
                format!(
                    "{} / {}",
                    a.curios.count_ones(),
                    crate::world::level::home::NESTS.len()
                ),
            ),
            (
                "home.lap",
                a.flight_ticks
                    .map_or_else(|| t("home.notimed").to_string(), elapsed),
            ),
            (
                "home.paintlap",
                a.paint_ticks
                    .map_or_else(|| t("home.notimed").to_string(), elapsed),
            ),
            ("home.record", format!("{} / 5", a.targets)),
            ("home.gloves", a.punches.to_string()),
        ];
        for (j, (key, val)) in entries.iter().enumerate() {
            let y = -130. + 56. * j as f32;
            pair(p, c + vec2(0., y), t(key), val, width);
            p.fading_line(
                c + vec2(-width * 0.5, y + 27.),
                c + vec2(width * 0.5, y + 27.),
                1.,
                GOLD.with_w(0.41),
            )
        }
        let s = t("home.relax");
        p.text(
            c + vec2(0., 207.),
            Align::Center,
            &sans(18.).color(AETHER).fit(p.fonts, s, width + 20.),
            s,
        );
    }
}

impl Ui {
    pub(super) fn draw_home_panel(&self, p: &mut Painter, icons: &IconSet) {
        let Some(panel) = self.house.panel else {
            return;
        };
        let area = paper(p.w, p.h);
        let w = area.size().x - 76.;
        let x = area.center().x;
        let pt = |y: f32| vec2(x, area.min.y + y);
        let shade = theme::ABYSS;
        p.gradient(
            Rect::new(0., 0., p.w, p.h),
            [
                shade.with_w(0.),
                shade.with_w(0.59),
                shade.with_w(0.64),
                shade.with_w(0.04),
            ],
        );
        super::screens::panel(p, area);
        p.fading_line(
            pt(74.) - vec2(0.5 * w, 0.),
            pt(74.) + vec2(0.5 * w, 0.),
            1.3,
            GOLD.with_w(0.629),
        );
        for s in [-1., 1.] {
            p.diamond(pt(74.) + vec2(s * 64., 0.), 3.1, GOLD);
        }
        p.star(pt(74.), 8.1, 0., theme::GOLD_BRIGHT);
        let idx = match panel {
            Panel::Case(n) | Panel::Sill(n) => n,
            Panel::Book => self.settings.home.bookmark as usize % NOTES.len(),
        };
        let chapter = Chapter::ALL[idx];
        let (count, all) = suns(&self.settings, chapter);
        let present = self.settings.has_relic(chapter);
        let (eyebrow, name, desc) = match panel {
            Panel::Case(_) => {
                let (name, body) = if present {
                    LABELS[idx]
                } else {
                    ("home.blank", "home.empty")
                };
                ("home.gallery", name, body)
            }
            Panel::Sill(_) => {
                let (tag, note, clue) = TRINKETS[idx];
                if self.settings.home.curios & (1 << idx) != 0 {
                    ("home.curios", tag, note)
                } else {
                    ("home.curios", "home.missing", clue)
                }
            }
            Panel::Book => ("home.read", NOTES[idx].0, NOTES[idx].1),
        };
        let small = t(eyebrow).to_uppercase();
        p.text(
            pt(43.),
            Align::Center,
            &sans(16.).tracking(0.12).color(GOLD).fit(p.fonts, &small, w),
            &small,
        );
        let title = t(name);
        p.text(
            pt(118.),
            Align::Center,
            &display(33.).color(IVORY).fit(p.fonts, title, w),
            title,
        );
        let start = if matches!(panel, Panel::Case(_)) {
            180.
        } else {
            165.
        };
        let mut para =
            Paragraph::balanced(p.fonts, icons, t(desc), sans(21.).color(IVORY), w - 8.);
        if para.height() > 151. {
            para = Paragraph::balanced(p.fonts, icons, t(desc), sans(18.).color(IVORY), w - 6.);
        }
        p.paragraph(pt(start), Align::Center, &para, usize::MAX, icons);
        match panel {
            Panel::Book => {
                let n = idx + 1;
                let s = format!("{}  {n}  /  {}", t("home.page"), NOTES.len());
                p.text(pt(326.), Align::Center, &sans(17.).color(GOLD), &s);
            }
            Panel::Sill(_) => {
                let n = self.settings.home.curios.count_ones();
                let caption = format!("{n}  /  {}", TRINKETS.len());
                p.text(pt(328.), Align::Center, &sans(17.).color(GOLD), &caption);
            }
            Panel::Case(_) => {
                if present || count != 0 {
                    let s = t(chapter.card()[1]);
                    p.text(
                        pt(151.),
                        Align::Center,
                        &sans(16.).tracking(0.061).color(AETHER).fit(p.fonts, s, w),
                        s,
                    );
                }
                let mut at = pt(316.) - vec2(all.saturating_sub(1) as f32 * 18., 0.);
                let mask = self.settings.sun_mask(chapter);
                for j in 0..all {
                    if mask & (1 << j) != 0 {
                        p.star(at, 13., PI * 0.25, GOLD);
                        p.star(at, 10., 0., theme::GOLD_BRIGHT);
                    } else {
                        p.star_outline(at, 11., 1.5, MIST.with_w(0.68))
                    }
                    at.x += 36.;
                }
            }
        }
        let rows = self.home_rows(panel, p.w, p.h);
        let y = rows[0].rect.min.y - 11.;
        p.fading_line(
            vec2(x - w * 0.5, y),
            vec2(x + w * 0.5, y),
            1.3,
            GOLD.with_w(0.714),
        );
        for (j, row) in rows.iter().enumerate() {
            let selected = self.menu.selected == j;
            let tone = if selected { theme::GOLD_BRIGHT } else { IVORY };
            let r = row.rect;
            if selected {
                p.rounded(r, 6., |_| GOLD.with_w(0.144));
                p.rounded_outline(r, 6., 1.1, GOLD.with_w(0.547));
            }
            if row.item.is_value() {
                let (label, val) = match row.item {
                    Item::Language => (
                        "ui.options.language",
                        self.settings.lang.native_name().to_string(),
                    ),
                    Item::TurnPiece => ("home.rotate", format!("{}°", self.house.turn * 45)),
                    _ => match panel {
                        Panel::Book => ("home.browse", format!("{:02} / 04", idx + 1)),
                        Panel::Sill(_) => (
                            "home.nook",
                            format!("{:02} / {:02}", idx + 1, TRINKETS.len()),
                        ),
                        Panel::Case(_) => ("home.shelf", format!("{:02} / 12", idx + 1)),
                    },
                };
                let v = row.value_rect();
                let tag = t(label);
                p.text(
                    vec2(r.min.x + 18., r.center().y),
                    Align::Left,
                    &sans(20.)
                        .color(tone)
                        .fit(p.fonts, tag, v.min.x - r.min.x - 23.),
                    tag,
                );
                p.text(
                    v.center(),
                    Align::Center,
                    &sans(20.).color(tone).fit(p.fonts, &val, v.size().x - 58.),
                    &val,
                );
                for s in [-1., 1.] {
                    let point = v.center() + vec2(s * (v.size().x * 0.5 - 10.), 0.);
                    for a in [-1., 1.] {
                        p.line(point, point + vec2(-7. * s, 7. * a), 2., tone)
                    }
                }
            } else {
                let label = t(match row.item {
                    Item::Back => "home.close",
                    _ => row.item.label(),
                });
                p.text(
                    r.center(),
                    Align::Center,
                    &display(23.).color(tone).fit(p.fonts, label, w - 20.),
                    label,
                );
            }
        }
    }
}
