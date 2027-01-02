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
    pub(super) fn text(&self, field: &str) -> String {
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

pub(super) const PLACES: [Destination; 12] = [
    Destination::new("00", 0.214, 0.580, Some(Chapter::Prologue)),
    Destination::new("court", 0.648, 0.655, Some(Chapter::Court)),
    Destination::new("02", 0.603, 0.444, Some(Chapter::Harbour)),
    Destination::new("01", 0.187, 0.835, Some(Chapter::Canopy)),
    Destination::new("03", 0.783, 0.836, Some(Chapter::Necropolis)),
    Destination::new("04", 0.515, 0.169, Some(Chapter::Pass)),
    Destination::new("05", 0.408, 0.879, Some(Chapter::Lagoon)),
    Destination::new("06", 0.835, 0.502, Some(Chapter::Mine)),
    Destination::new("07", 0.174, 0.218, Some(Chapter::Keep)),
    Destination::new("08", 0.887, 0.298, Some(Chapter::Basalt)),
    Destination::new("09", 0.804, 0.132, Some(Chapter::Orrery)),
    Destination::new("10", 0.367, 0.411, Some(Chapter::Roots)),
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
    Leaf(i8),
    CloseJournal,
    /// The answers to `Atlas::leaving`.
    Stay,
    Go,
}

#[derive(Clone, Copy)]
struct Zoom {
    start: f32,
    from: f32,
    to: f32,
}

#[derive(Default)]
pub(super) struct Atlas {
    pub(super) finish: Option<Finish>,
    mode: Focus,
    tool: usize,
    card: bool,
    restart: bool,
    /// The next departure forgets what happened there.
    anew: bool,
    journal: bool,
    gallery: bool,
    drag: Option<(Vec2, Vec2, Option<Hit>)>,
    moved: bool,
    hover: Option<Hit>,
    last_focus: Option<(usize, f32)>,
    zoom: Option<Zoom>,
    list: bool,
    pub(super) save_error: bool,
    failed: Option<bool>,
    /// Where the map was opened and closes again. `None`: after a trip, when she goes home.
    from: Option<Screen>,
    /// Asks before the expedition behind the map is left for a destination, or before any is started over.
    leaving: Option<(Chapter, bool)>,
    /// The answer to that question is yes.
    yes: bool,
    /// Where she was going when the expedition behind her could not be saved.
    bound: Option<(Chapter, bool)>,
    /// A revisit where the scene is already resident.
    stamp: Option<(f32, UiAction)>,
}

impl Atlas {
    fn focus(&mut self, book: &mut Passport, n: usize, now: f32) {
        if book.index() != n {
            self.restart = false;
            self.last_focus = Some((book.index(), now));
            book.focus = PLACES[n].id.into();
        }
        book.center();
    }
    // Accumulate wheel ticks on the destination, not on the intermediate
    // scale. A pinch follows the fingers immediately, even during a glide.
    fn magnify(&mut self, book: &mut Passport, delta: f32, now: f32, instant: bool) {
        if instant {
            self.zoom = None;
            book.zoom_to(book.zoom * delta.exp());
        } else {
            let to = (self.zoom.map_or(book.zoom, |z| z.to) * delta.exp()).clamp(1., 2.5);
            self.zoom = Some(Zoom { start: now, from: book.zoom, to });
        }
    }

    fn advance_zoom(&mut self, book: &mut Passport, now: f32, reduced: bool) {
        let Some(z) = self.zoom else { return };
        let t = (now - z.start) / 0.19;
        if reduced || t >= 1. {
            book.zoom_to(z.to);
            self.zoom = None;
        } else {
            book.zoom_to(z.from + (z.to - z.from) * theme::ease_out(t));
        }
    }

    fn turn(&self, now: f32, reduced: bool) -> Option<(usize, f32)> {
        self.last_focus.and_then(|(old, start)| {
            let t = ((now - start) / 0.32).clamp(0., 1.);
            (!reduced && t < 1.).then_some((old, t * t * (3. - 2. * t)))
        })
    }
}

const TOOLS: [Hit; 7] =
    [Hit::Toggle, Hit::Options, Hit::Journal, Hit::Back, Hit::Zoom(-1), Hit::Center, Hit::Zoom(1)];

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
        // Wide touch devices have room for the full notebook. Keep extra
        // monitor width on the desk instead of stretching the painted islands.
        let compact = w < 1190.0 || compact && w < 1440.0;
        let show_list = if compact { a.list } else { !s.passport.collapsed };
        let panels = if compact {
            0.
        } else if show_list {
            619.
        } else {
            340.
        };
        let height = h - 144.;
        let margin = (touch::safe_margin(w) + 6.).max((w - panels - height * 1.60) * 0.5);
        let area = Rect::new(margin, 78., w - margin * 2., height);
        let list =
            show_list.then(|| Rect::new(margin, area.min.y, if compact { 316.0 } else { 265.0 }, area.size().y));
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
            Rect::new(margin + 181.0, 15.0, 110.0, 50.0),
            Rect::new(w - margin - 291.0, 15.0, 187.0, 50.0),
            Rect::new(w - margin - 98.0, 15.0, 98.0, 50.0),
            Rect::new(area.max.x - 164.0, h - 59.0, 50.0, 50.0),
            Rect::new(area.max.x - 107.0, h - 59.0, 50.0, 50.0),
            Rect::new(area.max.x - 50.0, h - 59.0, 50.0, 50.0),
        ];
        Self { area, map, list, card, compact, tools }
    }
    fn sheet(&self, book: &Passport) -> Rect {
        // The bottom sheet crops the paper without squashing the geography.
        let base = vec2(self.map.size().x, self.area.size().y);
        let size = base * book.zoom;
        let pan = book.visible_pan();
        let mut min = self.map.center() - size * 0.5 + base * pan;
        if self.compact && self.card.is_some() {
            let focus = PLACES[book.index()].at.y;
            let margin = (book.zoom - 1.0) * 0.5;
            let home = ((0.5 - focus) * book.zoom).clamp(-margin, margin);
            min.y = (self.map.center().y - focus * size.y + (pan.y - home) * base.y)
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
        let y = if self.compact { card.center().y - 12.0 } else { card.max.y - 114.0 };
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
                if PLACES[s.passport.index()].chapter.is_some_and(|c| s.replayable(c)) && self.button(r, true).contains(p) {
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
    pub(super) fn index(&self) -> usize {
        PLACES.iter().position(|d| d.id == self.focus).unwrap_or(0)
    }
    fn clamp_pan(&self, pan: Vec2) -> Vec2 {
        let edge = Vec2::splat((self.zoom - 1.) * 0.5);
        pan.clamp(-edge, edge)
    }
    // An older save can place the sheet past its edge. Clip the view
    // without rewriting the passport just for opening the atlas at home.
    fn visible_pan(&self) -> Vec2 {
        self.clamp_pan(self.pan)
    }
    fn centered_pan(&self) -> Vec2 {
        self.clamp_pan((Vec2::splat(0.5) - PLACES[self.index()].at) * self.zoom)
    }
    fn center(&mut self) {
        self.pan = self.centered_pan();
    }
    fn zoom_to(&mut self, scale: f32) {
        // Let the focus move inwards as the paper grows. Otherwise an
        // island near the edge can disappear while zooming into its pin.
        let offset = (self.visible_pan() - self.centered_pan()) / self.zoom;
        self.zoom = scale.clamp(1., 2.5);
        self.pan = self.clamp_pan(self.centered_pan() + self.zoom * offset);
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
        self.entered(Screen::Levels);
    }
    /// Lays the map over the game or its pause menu. Closing it leads back there.
    /// An expedition behind it stands still, unchanged, until she departs for another place.
    pub(crate) fn open_map(&mut self) -> bool {
        if !self.can_open_map() {
            return false;
        }
        // The exhibits at home are closed by then.
        let from = if self.house.panel.is_some() { Screen::Play } else { self.screen };
        // It only interrupts: whatever was being said goes on afterwards.
        let (dialogue, hints) = (std::mem::take(&mut self.dialogue), std::mem::take(&mut self.hints));
        let card = self.card;
        self.show_map();
        (self.dialogue, self.hints, self.card) = (dialogue, hints, card);
        self.atlas.from = Some(from);
        true
    }
    /// The expedition behind the map has not ended.
    pub(super) fn map_over_run(&self) -> bool {
        self.chapter != Chapter::Home && self.atlas.from.is_some()
    }
    /// Where she stands while the map is open.
    fn here(&self) -> Option<Chapter> {
        self.map_over_run().then_some(self.chapter)
    }
    /// Commits the expedition behind the map exactly like a return home, then departs.
    pub(crate) fn leave_for(&mut self, run: Run, chapter: Chapter, fresh: bool) -> Vec<UiAction> {
        let mut out = vec![];
        let anew = self.atlas.anew;
        let safe = self.return_to_map(run, false);
        self.atlas.anew = anew;
        self.settings.passport.focus = destination(chapter).id.into();
        if safe {
            self.depart(chapter, fresh, &mut out);
        } else {
            self.atlas.bound = Some((chapter, fresh));
        }
        out
    }
    pub(crate) fn failed_flight(&mut self, fresh: bool) {
        self.show_map();
        self.atlas.failed = Some(fresh);
    }

    fn pointer_hit(&mut self, layout: &Layout, view: &View) -> Option<Hit> {
        self.atlas.hover = None;
        let book = &mut self.settings.passport;
        if view.touch.zoom != 0.0 && !self.atlas.journal && self.atlas.leaving.is_none() {
            let instant = self.settings.reduced_motion || view.touch.pinching || view.touch.active;
            self.atlas.magnify(book, view.touch.zoom, self.time, instant);
        }
        if view.touch.pinching || view.touch.zoom != 0.0 {
            self.atlas.moved = true;
        }
        let Some((pos, down)) = view.touch.pointer else {
            self.atlas.drag = None;
            return None;
        };
        let p = pos / paint::layout_scale(view.aspect);
        let hit = if self.atlas.leaving.is_some() {
            draw::leave_buttons(layout.area).into_iter().find(|(r, _)| r.contains(p)).map(|(_, hit)| hit)
        } else if self.atlas.journal {
            draw::journal_buttons(layout.area).into_iter().find(|(r, _)| r.contains(p)).map(|(_, hit)| hit)
        } else {
            layout.hit(p, &self.settings)
        };
        if !view.touch.pinching && (down || view.device == Device::KeyboardMouse) {
            self.atlas.hover = hit;
        }
        if down {
            if let Some((start, pan, initial)) = self.atlas.drag {
                if p.distance(start) > 6.0 {
                    self.atlas.moved = true;
                    self.atlas.hover = None;
                    if layout.map.contains(start)
                        && !layout.list.is_some_and(|r| r.contains(start))
                        && matches!(initial, None | Some(Hit::Pin(_)))
                        && !view.touch.pinching
                        && !self.atlas.journal
                        && self.atlas.leaving.is_none()
                    {
                        self.atlas.zoom = None;
                        let delta = (p - start) / vec2(layout.map.size().x, layout.area.size().y);
                        self.settings.passport.pan = self.settings.passport.clamp_pan(pan + delta);
                    }
                }
            } else {
                self.atlas.drag = Some((p, self.settings.passport.visible_pan(), hit));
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
        self.atlas.advance_zoom(&mut self.settings.passport, self.time, self.settings.reduced_motion);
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
                self.atlas.anew = true;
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
        let mut clicked = false;
        let hit = if self.atlas.save_error || self.atlas.failed.is_some() {
            let click = view.touch.pointer.filter(|(_, d)| *d).map(|(p, _)| p / scale);
            if back || click.is_some_and(|p| draw::error_buttons(layout.area).1.contains(p)) {
                Some(Hit::Back)
            } else if i.confirm.pressed || click.is_some_and(|p| draw::error_buttons(layout.area).0.contains(p)) {
                Some(Hit::Retry)
            } else {
                None
            }
        } else if self.atlas.leaving.is_some() {
            if i.nav.length_squared() > 0.25 {
                self.atlas.yes = !self.atlas.yes;
                ev.push(Event::Sfx(Sfx::UiMove, Vec3::ZERO));
            }
            match self.pointer_hit(&layout, view) {
                _ if back => Some(Hit::Stay),
                None if i.confirm.pressed => Some(if self.atlas.yes { Hit::Go } else { Hit::Stay }),
                hit => hit,
            }
        } else if i.map.pressed {
            // The same key folds the map, whatever lies open on it.
            ev.push(Event::Sfx(Sfx::UiBack, Vec3::ZERO));
            self.leave_map(out);
            return;
        } else if back {
            Some(Hit::Back)
        } else if let Some(hit) = self.pointer_hit(&layout, view) {
            clicked = true;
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
                a.focus(&mut self.settings.passport, next, self.time);
            } else if a.card && i.nav.y != 0.0 && PLACES[n].chapter.is_some_and(|c| self.settings.replayable(c)) {
                a.restart = !a.restart;
            } else if a.mode == Focus::Tools {
                let step = if i.nav.x - i.nav.y > 0.0 { 1 } else { TOOLS.len() - 1 };
                a.tool = (a.tool + step) % TOOLS.len();
            } else {
                let next = neighbor(n, i.nav, a.mode == Focus::List);
                a.focus(&mut self.settings.passport, next, self.time);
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
        ev.push(Event::Sfx(if matches!(hit, Hit::Back | Hit::CloseJournal | Hit::Stay) { Sfx::UiBack } else { Sfx::UiAccept }, Vec3::ZERO));
        let here = self.here();
        let a = &mut self.atlas;
        // Beside the map the card shows all it has: its buttons need no click to open it first.
        let open = a.card || clicked && !layout.compact;
        match hit {
            // Dismiss without discarding progress. Travel still requires a successful save.
            Hit::Back if a.save_error => {
                a.save_error = false;
                a.bound = None;
                // A failed snapshot must never tear down the level. Back
                // cancels the return while Retry can still make a safe copy.
                if self.chapter != Chapter::Home && a.finish.is_none() {
                    self.settings.passport.on_map = false;
                    self.screen = Screen::Pause;
                    (self.returning, self.starting_over) = (false, false);
                    self.entered(Screen::Pause);
                }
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
                    a.list = false;
                }
                a.mode = Focus::Map;
            }
            Hit::Journal => {
                a.journal = true;
                a.gallery = false;
            }
            Hit::CloseJournal => {
                a.gallery = false;
                a.journal = false;
            }
            Hit::Gallery => a.gallery = !a.gallery,
            Hit::Leaf(dir) => {
                let next = neighbor(n, Vec2::X * dir as f32, true);
                a.focus(&mut self.settings.passport, next, self.time);
            }
            Hit::Options => self.open_page(Screen::Options),
            Hit::Center => self.settings.passport.center(),
            Hit::Zoom(z) => {
                a.magnify(&mut self.settings.passport, z as f32 * 0.25, self.time, self.settings.reduced_motion);
            }
            Hit::Pin(idx) => {
                a.focus(&mut self.settings.passport, idx, self.time);
                a.mode = Focus::Map;
                a.list = false;
                a.card = true;
                a.restart = false;
            }
            Hit::Stay => (a.leaving, a.anew) = (None, false),
            Hit::Go => {
                if let Some((chapter, fresh)) = a.leaving.take() {
                    if here.is_some() {
                        out.push(UiAction::Leave { chapter, fresh });
                    } else {
                        self.depart(chapter, fresh, out);
                    }
                }
            }
            Hit::Primary if !open => {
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
                if hit == Hit::Restart && (!open || !self.settings.replayable(chapter)) {
                    return;
                }
                if hit == Hit::Restart {
                    (a.restart, a.anew) = (true, true);
                }
                let fresh = a.failed.take().unwrap_or(!self.settings.resumable(chapter) || hit == Hit::Restart);
                if here == Some(chapter) && !fresh {
                    // She is already there.
                    self.save();
                    self.screen = Screen::Play;
                    out.push(UiAction::Resume);
                } else if here.is_some() || a.anew {
                    (a.leaving, a.yes) = (Some((chapter, fresh)), false);
                } else {
                    self.depart(chapter, fresh, out);
                }
            }
        }
    }

    fn depart(&mut self, chapter: Chapter, fresh: bool, out: &mut Vec<UiAction>) {
        if std::mem::take(&mut self.atlas.anew) {
            self.settings.start_over(chapter);
        }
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

    /// Back to where the map was opened. After a trip that is beside the table at home.
    fn leave_map(&mut self, out: &mut Vec<UiAction>) {
        self.save();
        if self.atlas.from == Some(Screen::Pause) {
            self.screen = Screen::Pause;
            self.entered(Screen::Pause);
            self.select(Item::Levels);
        } else if self.chapter == Chapter::Home || self.atlas.from.is_some() {
            self.screen = Screen::Play;
            out.push(UiAction::Resume);
        } else {
            self.start(UiAction::Home, out);
        }
    }
    /// An expedition was left early, but its save needed a second try. She goes where she was going.
    fn after_save(&mut self, out: &mut Vec<UiAction>) {
        if self.chapter != Chapter::Home && self.atlas.finish.is_none() {
            match self.atlas.bound.take() {
                Some((chapter, fresh)) => self.depart(chapter, fresh, out),
                None => self.leave_map(out),
            }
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
