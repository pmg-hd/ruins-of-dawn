//! Menu structure, layout and navigation. Drawing lives in `screens`.
use super::{Screen, paint::Rect, theme::approach};
use crate::types::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    Continue,
    NewGame,
    Resume,
    Restart,
    Options,
    Controls,
    Credits,
    QuitToTitle,
    Exit,
    Back,
    Language,
    Quality,
    Music,
    Effects,
    Sensitivity,
    InvertY,
    TouchButtons,
    Stick,
    /// Device tabs of the controls page.
    Tabs,
}
impl Item {
    pub fn label(self) -> &'static str {
        match self {
            Item::Continue => "ui.menu.continue",
            Item::NewGame => "ui.menu.new_game",
            Item::Resume => "ui.menu.resume",
            Item::Restart => "ui.menu.restart",
            Item::Options => "ui.menu.options",
            Item::Controls | Item::Tabs => "ui.menu.controls",
            Item::Credits => "ui.menu.credits",
            Item::QuitToTitle => "ui.menu.quit",
            Item::Exit => "ui.menu.exit",
            Item::Back => "ui.menu.back",
            Item::Language => "ui.options.language",
            Item::Quality => "ui.options.quality",
            Item::Music => "ui.options.music",
            Item::Effects => "ui.options.effects",
            Item::Sensitivity => "ui.options.sensitivity",
            Item::InvertY => "ui.options.invert_y",
            Item::TouchButtons => "ui.options.touch_buttons",
            Item::Stick => "ui.options.stick",
        }
    }
    pub fn is_slider(self) -> bool {
        matches!(self, Item::Music | Item::Effects | Item::Sensitivity)
    }
    /// Left and right change it.
    pub fn is_value(self) -> bool {
        self.is_slider()
            || matches!(
                self,
                Item::Language
                    | Item::Quality
                    | Item::InvertY
                    | Item::TouchButtons
                    | Item::Stick
                    | Item::Tabs
            )
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub item: Item,
    pub rect: Rect,
}
impl Row {
    /// Part of an options row that holds the value.
    pub fn value_rect(&self) -> Rect {
        let r = self.rect;
        if self.item == Item::Tabs {
            return r;
        }
        Rect {
            min: vec2(r.min.x + r.size().x * 0.46, r.min.y),
            max: r.max - vec2(18.0, 0.0),
        }
    }
    pub fn slider_track(&self) -> Rect {
        let v = self.value_rect();
        Rect {
            min: vec2(v.min.x + 8.0, v.min.y),
            max: vec2(v.max.x - 74.0, v.max.y),
        }
    }
}

/// What decides which rows a screen has.
#[derive(Clone, Copy, Debug, Default)]
pub struct Context {
    pub can_continue: bool,
    pub can_exit: bool,
    /// The game is or has been played with fingers.
    pub touch: bool,
}

const ROW: f32 = 50.0;

/// Panel behind the options, controls and credits pages.
pub fn page_panel(w: f32, h: f32) -> Rect {
    Rect::centered(vec2(w * 0.5, h * 0.5 + 6.0), 880.0, 610.0)
}

pub fn rows(screen: Screen, ctx: &Context, w: f32, h: f32) -> Vec<Row> {
    use Item::*;
    let column = |items: &[Item], center: f32, top: f32, width: f32| -> Vec<Row> {
        let row = |(i, item): (usize, &Item)| Row {
            item: *item,
            rect: Rect::new(center - width * 0.5, top + i as f32 * ROW, width, ROW),
        };
        items.iter().enumerate().map(row).collect()
    };
    let panel = page_panel(w, h);
    let back = |rows: &mut Vec<Row>| {
        let c = vec2(w * 0.5, panel.max.y - 44.0);
        rows.push(Row {
            item: Back,
            rect: Rect::centered(c, 260.0, ROW),
        });
    };
    match screen {
        Screen::Play => vec![],
        Screen::Title => {
            let mut items = vec![NewGame, Options, Controls, Credits];
            if ctx.can_continue {
                items.insert(0, Continue);
            }
            if ctx.can_exit {
                items.push(Exit);
            }
            let top = h - 34.0 - ROW * items.len() as f32;
            column(&items, title_center(w), top.min(h * 0.5 + 58.0), 340.0)
        }
        Screen::Pause => column(
            &[Resume, Restart, Options, Controls, QuitToTitle],
            pause_center(w),
            h * 0.5 - 90.0,
            400.0,
        ),
        Screen::Options => {
            let mut items = vec![Language, Quality, Music, Effects, Sensitivity, InvertY];
            // Taller rows where they fit: these are dragged and tapped more precisely.
            let (mut top, mut pitch, mut height) = (122.0, 64.0, 58.0);
            if ctx.touch {
                items.extend([TouchButtons, Stick]);
                (top, pitch, height) = (106.0, 54.0, 50.0);
            }
            let mut rows = column(&items, w * 0.5, 0.0, panel.size().x - 90.0);
            for (i, r) in rows.iter_mut().enumerate() {
                let y = panel.min.y + top + i as f32 * pitch;
                r.rect = Rect::new(r.rect.min.x, y, r.rect.size().x, height);
            }
            back(&mut rows);
            rows
        }
        Screen::Controls => {
            let tabs = Rect::new(
                panel.min.x + 60.0,
                panel.min.y + 96.0,
                panel.size().x - 120.0,
                ROW,
            );
            let mut rows = vec![Row {
                item: Tabs,
                rect: tabs,
            }];
            back(&mut rows);
            rows
        }
        Screen::Credits => {
            let mut rows = vec![];
            back(&mut rows);
            rows
        }
        Screen::Dead => column(&[Restart, QuitToTitle], w * 0.5, h * 0.5 + 92.0, 440.0),
        Screen::Ending => column(&[QuitToTitle], w * 0.5, h - 84.0, 360.0),
    }
}
/// The title column stays left so that the scene remains visible.
pub fn title_center(w: f32) -> f32 {
    (w * 0.27).max(286.0)
}
pub fn pause_center(w: f32) -> f32 {
    (w * 0.25).max(250.0)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    /// The selection moved.
    Moved,
    Activate(Item),
    /// Next (+1) or previous (-1) value.
    Adjust(Item, i32),
    /// Absolute position on a slider or tab bar, 0..1.
    Set(Item, f32),
    Back,
}

#[derive(Default)]
pub struct Menu {
    pub selected: usize,
    /// Eased highlight per row.
    pub glow: [f32; 12],
    grabbed: Option<usize>,
    pointer: Option<Vec2>,
    was_down: bool,
}
impl Menu {
    pub fn open(&mut self) {
        // The pointer is kept: only moving it should change the selection of the new screen.
        *self = Self {
            pointer: self.pointer,
            was_down: self.was_down,
            ..Default::default()
        };
    }

    pub fn animate(&mut self, dt: f32) {
        for (i, g) in self.glow.iter_mut().enumerate() {
            approach(g, if i == self.selected { 1.0 } else { 0.0 }, 16.0, dt);
        }
    }

    pub fn input(
        &mut self,
        rows: &[Row],
        i: &Input,
        pointer: Option<(Vec2, bool)>,
    ) -> Vec<Command> {
        let mut out = vec![];
        if rows.is_empty() {
            return out;
        }
        self.selected = self.selected.min(rows.len() - 1);
        self.point(rows, pointer, &mut out);
        self.navigate(rows, i, &mut out);
        out
    }

    fn navigate(&mut self, rows: &[Row], i: &Input, out: &mut Vec<Command>) {
        if i.nav.y.abs() > 0.5 && rows.len() > 1 {
            let step = if i.nav.y > 0.0 { rows.len() - 1 } else { 1 };
            self.selected = (self.selected + step) % rows.len();
            out.push(Command::Moved);
        }
        let item = rows[self.selected].item;
        if i.nav.x.abs() > 0.5 && item.is_value() {
            out.push(Command::Adjust(item, i.nav.x.signum() as i32));
        }
        if i.confirm.pressed {
            out.push(if item.is_value() {
                Command::Adjust(item, 1)
            } else {
                Command::Activate(item)
            });
        }
        if i.back.pressed || i.pause.pressed {
            out.push(Command::Back);
        }
    }

    fn point(&mut self, rows: &[Row], pointer: Option<(Vec2, bool)>, out: &mut Vec<Command>) {
        let Some((pos, down)) = pointer else {
            // A lifted finger leaves no pointer behind.
            self.pointer = None;
            self.release(rows, out);
            return;
        };
        let moved = self.pointer.is_none_or(|p| p.distance(pos) > 0.5);
        self.pointer = Some(pos);
        let under = rows.iter().position(|r| r.rect.contains(pos));
        let pressed = down && !self.was_down;
        if let Some(n) =
            under.filter(|n| (moved || pressed) && *n != self.selected && self.grabbed.is_none())
        {
            self.selected = n;
            out.push(Command::Moved);
        }
        if pressed {
            self.grabbed = under;
        }
        if let Some(row) = self
            .grabbed
            .filter(|_| down)
            .map(|n| rows[n.min(rows.len() - 1)])
        {
            if row.item.is_slider() && (moved || pressed) {
                let track = row.slider_track();
                let at = (pos.x - track.min.x) / track.size().x;
                out.push(Command::Set(row.item, at.clamp(0.0, 1.0)));
            }
        }
        if !down {
            self.release(rows, out);
        }
        self.was_down = down;
    }
    fn release(&mut self, rows: &[Row], out: &mut Vec<Command>) {
        self.was_down = false;
        let Some(row) = self.grabbed.take().and_then(|n| rows.get(n)) else {
            return;
        };
        let Some(pos) = self.pointer.filter(|p| row.rect.contains(*p)) else {
            return;
        };
        let v = row.value_rect();
        let at = ((pos.x - v.min.x) / v.size().x).clamp(0.0, 0.999);
        match row.item {
            i if i.is_slider() => {}
            Item::Tabs => out.push(Command::Set(Item::Tabs, at)),
            i if i.is_value() => out.push(Command::Adjust(i, if at < 0.5 { -1 } else { 1 })),
            i => out.push(Command::Activate(i)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const CTX: Context = Context {
        can_continue: true,
        can_exit: true,
        touch: true,
    };

    fn press() -> Btn {
        Btn {
            held: true,
            pressed: true,
            released: false,
        }
    }

    #[test]
    fn rows_stay_on_screen_and_apart_at_every_aspect() {
        for w in [960.0, 1280.0, 1600.0, 1680.0] {
            for s in [
                Screen::Title,
                Screen::Pause,
                Screen::Options,
                Screen::Controls,
                Screen::Credits,
                Screen::Dead,
                Screen::Ending,
            ] {
                let rows = rows(s, &CTX, w, 720.0);
                assert!(!rows.is_empty());
                for (i, r) in rows.iter().enumerate() {
                    assert!(
                        r.rect.min.min_element() >= 0.0
                            && r.rect.max.x <= w
                            && r.rect.max.y <= 720.0,
                        "{s:?} {r:?}"
                    );
                    assert!(r.rect.size().y >= 48.0, "{s:?}: rows must be easy to tap");
                    for other in &rows[i + 1..] {
                        assert!(
                            other.rect.min.y >= r.rect.max.y - 0.01,
                            "{s:?} rows overlap"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn navigation_wraps_and_activates() {
        let rows = rows(Screen::Pause, &CTX, 1280.0, 720.0);
        let mut m = Menu::default();
        let up = Input {
            nav: vec2(0.0, 1.0),
            ..Default::default()
        };
        assert_eq!(m.input(&rows, &up, None), [Command::Moved]);
        assert_eq!(m.selected, rows.len() - 1);
        let ok = Input {
            confirm: press(),
            ..Default::default()
        };
        assert_eq!(
            m.input(&rows, &ok, None),
            [Command::Activate(Item::QuitToTitle)]
        );
        let down = Input {
            nav: vec2(0.0, -1.0),
            ..Default::default()
        };
        m.input(&rows, &down, None);
        assert_eq!(m.selected, 0);
        let esc = Input {
            back: press(),
            pause: press(),
            ..Default::default()
        };
        assert_eq!(
            m.input(&rows, &esc, None),
            [Command::Back],
            "Escape is one step back, not two"
        );
    }

    #[test]
    fn clicks_need_press_and_release_on_the_same_row() {
        let rows = rows(Screen::Title, &CTX, 1280.0, 720.0);
        let mut m = Menu::default();
        let idle = Input::default();
        let (a, b) = (rows[1].rect.center(), rows[2].rect.center());
        m.input(&rows, &idle, Some((a, true)));
        assert_eq!(m.selected, 1);
        assert_eq!(
            m.input(&rows, &idle, Some((a, false))),
            [Command::Activate(Item::NewGame)]
        );
        m.input(&rows, &idle, Some((a, true)));
        m.input(&rows, &idle, Some((b, true)));
        assert!(
            !m.input(&rows, &idle, Some((b, false)))
                .iter()
                .any(|c| matches!(c, Command::Activate(_)))
        );
    }

    #[test]
    fn sliders_follow_the_pointer_outside_their_row() {
        let rows = rows(Screen::Options, &CTX, 1280.0, 720.0);
        let mut m = Menu::default();
        let row = rows
            .iter()
            .find(|r| r.item == Item::Music)
            .copied()
            .expect("music row");
        let track = row.slider_track();
        let idle = Input::default();
        let out = m.input(&rows, &idle, Some((track.center(), true)));
        assert!(out.contains(&Command::Set(Item::Music, 0.5)));
        let out = m.input(&rows, &idle, Some((track.max + 300.0, true)));
        assert!(out.contains(&Command::Set(Item::Music, 1.0)));
        assert!(
            m.input(&rows, &idle, Some((track.center(), false)))
                .is_empty()
        );
    }

    #[test]
    fn a_resting_mouse_does_not_fight_the_keyboard() {
        let rows = rows(Screen::Pause, &CTX, 1280.0, 720.0);
        let mut m = Menu::default();
        let at = Some((rows[2].rect.center(), false));
        m.input(&rows, &Input::default(), at);
        assert_eq!(m.selected, 2);
        let down = Input {
            nav: vec2(0.0, -1.0),
            ..Default::default()
        };
        m.input(&rows, &down, at);
        m.input(&rows, &Input::default(), at);
        assert_eq!(m.selected, 3);
    }
}
