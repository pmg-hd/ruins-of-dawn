//! Kaia's atlas. Only a destination backed by a real chapter can ever produce a trip.
use super::{
    expeditions::Passport,
    paint::{self, Rect},
    *,
};
use crate::i18n::t;

mod chart;
mod draw;
mod flight;
#[cfg(test)]
mod tests;

pub(super) struct Destination {
    pub id: &'static str,
    pub at: Vec2,
    pub chapter: Option<Chapter>,
}
impl Destination {
    const fn new(id: &'static str, x: f32, y: f32, chapter: Option<Chapter>) -> Self {
        Self { id, at: Vec2::new(x, y), chapter }
    }
    fn text(&self, field: &str) -> String {
        t(&format!("destination.{}.{field}", self.id)).to_owned()
    }
    fn status(&self, s: &Settings) -> &'static str {
        let Some(c) = self.chapter else { return "ui.unavailable" };
        if !s.passport.unlocked() {
            "ui.locked"
        } else if s.resumable(c) {
            "ui.active"
        } else if s.passport.cleared(c) {
            "ui.cleared"
        } else {
            "ui.available"
        }
    }
}

const PLACES: [Destination; 12] = [
    Destination::new("00", 0.23, 0.55, Some(Chapter::Prologue)),
    Destination::new("court", 0.55, 0.67, Some(Chapter::Court)),
    Destination::new("02", 0.55, 0.38, Some(Chapter::Harbour)),
    Destination::new("01", 0.15, 0.77, Some(Chapter::Canopy)),
    Destination::new("03", 0.70, 0.77, Some(Chapter::Necropolis)),
    Destination::new("04", 0.47, 0.14, Some(Chapter::Pass)),
    Destination::new("05", 0.36, 0.82, Some(Chapter::Lagoon)),
    Destination::new("06", 0.81, 0.52, Some(Chapter::Mine)),
    Destination::new("07", 0.25, 0.26, Some(Chapter::Keep)),
    Destination::new("08", 0.88, 0.30, Some(Chapter::Basalt)),
    Destination::new("09", 0.68, 0.19, Some(Chapter::Orrery)),
    Destination::new("10", 0.38, 0.43, Some(Chapter::Roots)),
];
pub(super) fn destination(c: Chapter) -> &'static Destination {
    PLACES.iter().find(|d| d.chapter == Some(c)).expect("chapter has an atlas pin")
}

#[derive(Default, Clone, Copy, PartialEq)]
enum Focus {
    #[default]
    Map,
    List,
    Tools,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Hit {
    Pin(usize),
    Toggle,
    Journal,
    Options,
    Back,
    Primary,
    Restart,
    Zoom(i8),
    Center,
    Retry,
    Gallery,
}

#[derive(Default)]
pub(super) struct Atlas {
    pub(super) finish: Option<Finish>,
    mode: Focus,
    tool: usize,
    card: bool,
    restart: bool,
    journal: bool,
    gallery: bool,
    drag: Option<(Vec2, Vec2, Option<Hit>)>,
    moved: bool,
    list: bool,
    pub(super) save_error: bool,
    failed: Option<bool>,
    /// A revisit where the scene is already resident.
    stamp: Option<(f32, UiAction)>,
}

const TOOLS: [Hit; 7] =
    [Hit::Toggle, Hit::Journal, Hit::Options, Hit::Back, Hit::Zoom(-1), Hit::Center, Hit::Zoom(1)];

struct Layout {
    area: Rect,
    map: Rect,
    list: Option<Rect>,
    card: Option<Rect>,
    compact: bool,
    tools: [Rect; 7],
}

impl Layout {
    fn new(w: f32, h: f32, compact: bool, s: &Settings, a: &Atlas) -> Self {
        let compact = compact || w < 1190.0;
        let margin = touch::safe_margin(w) + 6.0;
        let area = Rect::new(margin, 78.0, w - margin * 2.0, h - 144.0);
        let list = (if compact { a.list } else { !s.passport.collapsed })
            .then(|| Rect::new(margin, area.min.y, if compact { 316.0 } else { 265.0 }, area.size().y));
        let card = if !compact {
            Some(Rect::new(area.max.x - 326.0, area.min.y, 326.0, area.size().y))
        } else if a.card {
            Some(Rect::new(area.min.x, area.max.y - 262.0, area.size().x, 262.0))
        } else {
            None
        };
        let mut map = area;
        if !compact {
            if let Some(list) = list {
                map.min.x = list.max.x + 14.0;
            }
            if let Some(card) = card {
                map.max.x = card.min.x - 14.0;
            }
        } else if let Some(card) = card {
            map.max.y = card.min.y - 8.0;
        }
        let tools = [
            Rect::new(margin, 15.0, 175.0, 50.0),
            Rect::new(w - margin - 402.0, 15.0, 182.0, 50.0),
            Rect::new(w - margin - 214.0, 15.0, 110.0, 50.0),
            Rect::new(w - margin - 98.0, 15.0, 98.0, 50.0),
            Rect::new(map.max.x - 164.0, h - 59.0, 50.0, 50.0),
            Rect::new(map.max.x - 107.0, h - 59.0, 50.0, 50.0),
            Rect::new(map.max.x - 50.0, h - 59.0, 50.0, 50.0),
        ];
        Self { area, map, list, card, compact, tools }
    }
    fn sheet(&self, book: &Passport) -> Rect {
        // The bottom sheet crops the paper without squashing the geography.
        let base = vec2(self.map.size().x, self.area.size().y);
        let size = base * book.zoom;
        let mut min = self.map.center() - size * 0.5 + base * book.pan;
        if self.compact && self.card.is_some() {
            let focus = PLACES[book.index()].at.y;
            let margin = (book.zoom - 1.0) * 0.5;
            let home = ((0.5 - focus) * book.zoom).clamp(-margin, margin);
            min.y = (self.map.center().y - focus * size.y + (book.pan.y - home) * base.y)
                .clamp(self.map.max.y - size.y, self.map.min.y);
        }
        Rect { min, max: min + size }
    }
    fn row(&self, list: Rect, n: usize) -> Rect {
        let pitch = list.size().y / PLACES.len() as f32;
        Rect::new(list.min.x, list.min.y + n as f32 * pitch, list.size().x, pitch)
    }
    fn button(&self, card: Rect, second: bool) -> Rect {
        let width = if self.compact { 233.0 } else { card.size().x - 36.0 };
        let y = if self.compact { card.center().y - 12.0 } else { card.max.y - 113.0 };
        Rect::new(card.max.x - width - 18.0, y + if second { 51.0 } else { 0.0 }, width, 48.0)
    }
    fn hit(&self, p: Vec2, s: &Settings) -> Option<Hit> {
        for (r, hit) in self.tools.iter().zip(TOOLS) {
            if r.contains(p) {
                return Some(hit);
            }
        }
        if let Some(r) = self.list.filter(|r| r.contains(p)) {
            return (0..PLACES.len()).find(|&i| self.row(r, i).contains(p)).map(Hit::Pin);
        }
        if let Some(r) = self.card.filter(|r| r.contains(p)) {
            if PLACES[s.passport.index()].chapter.is_some() {
                if self.button(r, false).contains(p) {
                    return Some(Hit::Primary);
                }
                if self.button(r, true).contains(p) {
                    return Some(Hit::Restart);
                }
            }
            return None;
        }
        if !self.map.contains(p) {
            return None;
        }
        let sheet = self.sheet(&s.passport);
        PLACES
            .iter()
            .position(|d| {
                let at = sheet.min + sheet.size() * d.at;
                self.map.grow(-23.0).contains(at) && Rect::centered(at, 48.0, 48.0).contains(p)
            })
            .map(Hit::Pin)
    }
}

impl Passport {
    fn index(&self) -> usize {
        PLACES.iter().position(|d| d.id == self.focus).unwrap_or(0)
    }
    fn constrain(&mut self) {
        let edge = Vec2::splat((self.zoom - 1.0) * 0.5);
        self.pan = self.pan.clamp(-edge, edge);
    }
    fn center(&mut self) {
        self.pan = (Vec2::splat(0.5) - PLACES[self.index()].at) * self.zoom;
        self.constrain();
    }
    fn zoom_by(&mut self, delta: f32) {
        let before = self.zoom;
        self.zoom = (self.zoom * delta.exp()).clamp(1.0, 2.5);
        self.pan += (Vec2::splat(0.5) - PLACES[self.index()].at) * (self.zoom - before);
        self.constrain();
    }
}

fn neighbor(n: usize, dir: Vec2, list: bool) -> usize {
    let direction = vec2(dir.x, -dir.y);
    let step = if direction.x + direction.y > 0.0 { 1 } else { PLACES.len() - 1 };
    let next = (n + step) % PLACES.len();
    if list {
        return next;
    }
    let score = |d: &Destination| {
        let delta = d.at - PLACES[n].at;
        let along = delta.dot(direction);
        let across = delta.perp_dot(direction).abs();
        (along > 0.01 && across <= 1.4 * along).then_some(along + across * 1.65)
    };
    PLACES
        .iter()
        .enumerate()
        .filter_map(|(i, d)| score(d).map(|s| (i, s)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map_or(next, |(i, _)| i)
}

impl Ui {
    pub(crate) fn show_map(&mut self) {
        if !self.settings.passport.unlocked() {
            return;
        }
        self.screen = Screen::Levels;
        self.card = None;
        self.dialogue.clear();
        self.hints.clear();
        self.atlas = Atlas::default();
        self.settings.passport.constrain();
        self.entered(Screen::Levels);
    }
    pub(crate) fn failed_flight(&mut self, fresh: bool) {
        self.show_map();
        self.atlas.failed = Some(fresh);
    }

    fn pointer_hit(&mut self, layout: &Layout, view: &View) -> Option<Hit> {
        let book = &mut self.settings.passport;
        if view.touch.zoom != 0.0 {
            book.zoom_by(view.touch.zoom);
        }
        if view.touch.pinching || view.touch.zoom != 0.0 {
            self.atlas.moved = true;
        }
        let Some((pos, down)) = view.touch.pointer else {
            self.atlas.drag = None;
            return None;
        };
        let p = pos / paint::layout_scale(view.aspect);
        let hit = if self.atlas.journal {
            let (close, gallery) = draw::journal_buttons(layout.area);
            if close.contains(p) {
                Some(Hit::Back)
            } else if gallery.contains(p) {
                Some(Hit::Gallery)
            } else {
                None
            }
        } else {
            layout.hit(p, &self.settings)
        };
        if down {
            if let Some((start, pan, initial)) = self.atlas.drag {
                if p.distance(start) > 6.0 {
                    self.atlas.moved = true;
                    if layout.map.contains(start)
                        && matches!(initial, None | Some(Hit::Pin(_)))
                        && !view.touch.pinching
                        && !self.atlas.journal
                    {
                        self.settings.passport.pan =
                            pan + (p - start) / vec2(layout.map.size().x, layout.area.size().y);
                        self.settings.passport.constrain();
                    }
                }
            } else {
                self.atlas.drag = Some((p, self.settings.passport.pan, hit));
                self.atlas.moved = view.touch.pinching;
            }
        } else if let Some((start, _, original)) = self.atlas.drag.take()
            && !self.atlas.moved
            && start.distance(p) <= 6.0
            && original == hit
        {
            return hit;
        }
        None
    }

    pub(super) fn atlas_input(&mut self, i: &Input, view: &View, out: &mut Vec<UiAction>, ev: &mut Vec<Event>) {
        if !self.settings.passport.unlocked() {
            return;
        }
        if let Some((start, action)) = self.atlas.stamp {
            if self.time - start >= 0.35 || i.confirm.pressed || i.back.pressed {
                self.atlas.stamp = None;
                out.push(action);
            }
            return;
        }
        let scale = paint::layout_scale(view.aspect);
        let layout = Layout::new(
            720.0 * view.aspect / scale,
            720.0 / scale,
            self.phone || view.touch.active,
            &self.settings,
            &self.atlas,
        );
        let n = self.settings.passport.index();
        let back = i.back.pressed || i.pause.pressed;
        if self.atlas.finish.is_some() && !self.atlas.save_error {
            let click = view.touch.pointer.filter(|(_, down)| *down).map(|(p, _)| p / scale);
            let buttons = draw::finish_buttons(layout.area);
            let pressed = click.and_then(|p| buttons.iter().position(|r| r.contains(p)));
            if i.nav.x.abs() > 0.5 && self.atlas.restart != (i.nav.x > 0.0) {
                self.atlas.restart = !self.atlas.restart;
                ev.push(Event::Sfx(Sfx::UiMove, Vec3::ZERO));
            }
            let again = match pressed {
                Some(k) => k == 1,
                None if back => false,
                None if i.confirm.pressed => self.atlas.restart,
                None => return,
            };
            ev.push(Event::Sfx(Sfx::UiAccept, Vec3::ZERO));
            self.atlas.drag = None;
            self.atlas.restart = again;
            if again {
                let chapter = self.settings.passport.origin;
                self.depart(chapter, true, out);
                // Without a save the results stay, and so does the choice.
                if self.atlas.save_error {
                    return;
                }
            }
            self.atlas.finish = None;
            self.atlas.restart = false;
            if !again {
                self.start(UiAction::Home, out);
            }
            return;
        }
        let hit = if self.atlas.save_error || self.atlas.failed.is_some() {
            let click = view.touch.pointer.filter(|(_, d)| *d).map(|(p, _)| p / scale);
            if back || click.is_some_and(|p| draw::error_buttons(layout.area).1.contains(p)) {
                Some(Hit::Back)
            } else if i.confirm.pressed || click.is_some_and(|p| draw::error_buttons(layout.area).0.contains(p)) {
                Some(Hit::Retry)
            } else {
                None
            }
        } else if back {
            Some(Hit::Back)
        } else if let Some(hit) = self.pointer_hit(&layout, view) {
            Some(hit)
        } else if i.page != 0 && !self.atlas.journal {
            let a = &mut self.atlas;
            a.card = false;
            a.mode = match (a.mode, i.page > 0) {
                (Focus::Map, true) | (Focus::Tools, false) => Focus::List,
                (Focus::List, true) | (Focus::Map, false) => Focus::Tools,
                _ => Focus::Map,
            };
            a.list = a.mode == Focus::List;
            if a.list {
                self.settings.passport.collapsed = false;
            }
            ev.push(Event::Sfx(Sfx::UiMove, Vec3::ZERO));
            None
        } else if i.nav.length_squared() > 0.25 {
            let a = &mut self.atlas;
            if a.journal {
                let next = neighbor(n, i.nav, true);
                self.settings.passport.focus = PLACES[next].id.into();
                self.settings.passport.center();
            } else if a.card && i.nav.y != 0.0 && PLACES[n].chapter.is_some_and(|c| self.settings.resumable(c)) {
                a.restart = !a.restart;
            } else if a.mode == Focus::Tools {
                let step = if i.nav.x - i.nav.y > 0.0 { 1 } else { TOOLS.len() - 1 };
                a.tool = (a.tool + step) % TOOLS.len();
            } else {
                let next = neighbor(n, i.nav, a.mode == Focus::List);
                self.settings.passport.focus = PLACES[next].id.into();
                self.settings.passport.center();
                a.card = false;
                a.restart = false;
            }
            ev.push(Event::Sfx(Sfx::UiMove, Vec3::ZERO));
            None
        } else if i.confirm.pressed {
            Some(if self.atlas.journal {
                Hit::Gallery
            } else if self.atlas.mode == Focus::Tools {
                TOOLS[self.atlas.tool]
            } else if self.atlas.card && self.atlas.restart {
                Hit::Restart
            } else {
                Hit::Primary
            })
        } else {
            None
        };
        let Some(hit) = hit else { return };
        ev.push(Event::Sfx(if hit == Hit::Back { Sfx::UiBack } else { Sfx::UiAccept }, Vec3::ZERO));
        let a = &mut self.atlas;
        match hit {
            // Dismiss without discarding progress. Travel still requires a successful save.
            Hit::Back if a.save_error => {
                a.save_error = false;
                self.after_save(out);
            }
            Hit::Back if a.failed.is_some() => a.failed = None,
            Hit::Back if a.gallery => a.gallery = false,
            Hit::Back if a.journal => a.journal = false,
            Hit::Back if a.card => {
                a.card = false;
                a.restart = false;
            }
            Hit::Back if a.mode != Focus::Map || a.list => {
                a.mode = Focus::Map;
                a.list = false;
            }
            Hit::Back => self.leave_map(out),
            Hit::Toggle => {
                if layout.compact {
                    a.list = !a.list;
                    a.card = false;
                } else {
                    self.settings.passport.collapsed = !self.settings.passport.collapsed;
                }
                a.mode = Focus::Map;
            }
            Hit::Journal => {
                a.journal = true;
                a.gallery = false;
            }
            Hit::Gallery => a.gallery = !a.gallery,
            Hit::Options => self.open_page(Screen::Options),
            Hit::Center => self.settings.passport.center(),
            Hit::Zoom(z) => self.settings.passport.zoom_by(z as f32 * 0.25),
            Hit::Pin(idx) => {
                self.settings.passport.focus = PLACES[idx].id.into();
                self.settings.passport.center();
                a.mode = Focus::Map;
                a.list = false;
                a.card = true;
                a.restart = false;
            }
            Hit::Primary if !a.card => {
                a.mode = Focus::Map;
                a.card = true;
                a.list = false;
                a.restart = false;
                self.settings.passport.center();
            }
            Hit::Retry if a.save_error => {
                a.save_error = self.persistent && !self.settings.save();
                if !a.save_error {
                    self.after_save(out);
                }
            }
            Hit::Primary | Hit::Restart | Hit::Retry => {
                let Some(chapter) = PLACES[n].chapter else { return };
                let resume = self.settings.resumable(chapter);
                if hit == Hit::Restart && (!a.card || !resume) {
                    return;
                }
                let fresh = a.failed.take().unwrap_or(!resume || hit == Hit::Restart);
                self.depart(chapter, fresh, out);
            }
        }
    }

    fn depart(&mut self, chapter: Chapter, fresh: bool, out: &mut Vec<UiAction>) {
        if self.persistent && !self.settings.save() {
            self.atlas.save_error = true;
            return;
        }
        self.stats = None;
        self.hud = Default::default();
        let action = UiAction::Play { chapter, fresh };
        if self.settings.passport.origin == chapter && self.chapter == chapter {
            self.atlas.stamp = Some((self.time, action));
        } else {
            out.push(action);
        }
    }

    /// The atlas lies on the table at home. Closing it puts her back beside it.
    fn leave_map(&mut self, out: &mut Vec<UiAction>) {
        self.save();
        if self.chapter == Chapter::Home {
            self.screen = Screen::Play;
            out.push(UiAction::Resume);
        } else {
            self.start(UiAction::Home, out);
        }
    }
    /// An expedition was left early, but its save needed a second try.
    fn after_save(&mut self, out: &mut Vec<UiAction>) {
        if self.chapter != Chapter::Home && self.atlas.finish.is_none() {
            self.leave_map(out);
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Finish {
    pub stats: crate::game::Stats,
    pub secrets: u32,
    pub gems: u32,
    pub record: bool,
}
