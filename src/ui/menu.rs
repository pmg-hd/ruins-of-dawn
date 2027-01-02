//! Menu structure, layout and navigation. Drawing lives in `screens`.
use super::{Screen, paint::Rect, theme::approach};
use crate::types::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd)]
pub enum Item {
    Continue,
    NewGame,
    Home,
    Levels,
    Slot,
    ReturnMap,
    SaveReturn,
    Resume,
    Restart,
    StartOver,
    SureStartOver,
    Options,
    Controls,
    Credits,
    QuitToTitle,
    Exit,
    Back,
    // Options, see `Section`.
    Fullscreen,
    VSync,
    FrameLimit,
    ShowFps,
    Quality,
    Scale,
    Shadows,
    Antialiasing,
    Occlusion,
    Grass,
    Water,
    Shafts,
    Ink,
    Geometry,
    Music,
    Effects,
    Voice,
    Sensitivity,
    InvertY,
    Sprint,
    DualSense,
    TouchButtons,
    TouchSize,
    TouchOpacity,
    Stick,
    Language,
    ReducedMotion,
    CameraMotion,
    BodyPhysics,
    Subtitles,
    Costume,
    Beanie,
    Choker,
    Stance,
    /// Tabs of the options and controls pages.
    Tabs,
    Browse,
    TurnPiece,
}
impl Item {
    pub fn label(self) -> &'static str {
        match self {
            Item::Continue => "ui.menu.continue",
            Item::NewGame => "ui.menu.new_game",
            Item::Home => "home.title",
            Item::Browse => "home.browse",
            Item::TurnPiece => "home.turn",
            Item::Levels => "ui.map",
            Item::Slot => "ui.slot_next",
            Item::ReturnMap => "ui.pause_map",
            Item::SaveReturn => "ui.return_yes",
            Item::Resume => "ui.menu.resume",
            Item::Restart => "ui.menu.restart",
            Item::StartOver => "ui.start_over",
            Item::SureStartOver => "ui.start_over_sure",
            Item::Options => "ui.menu.options",
            Item::Controls | Item::Tabs => "ui.menu.controls",
            Item::Credits => "ui.menu.credits",
            Item::QuitToTitle => "ui.menu.quit",
            Item::Exit => "ui.menu.exit",
            Item::Back => "ui.menu.back",
            Item::Fullscreen => "ui.options.fullscreen",
            Item::VSync => "ui.options.vsync",
            Item::FrameLimit => "ui.options.frame_limit",
            Item::ShowFps => "ui.options.show_fps",
            Item::Quality => "ui.options.quality",
            Item::Scale => "ui.options.scale",
            Item::Shadows => "ui.options.shadows",
            Item::Antialiasing => "ui.options.antialiasing",
            Item::Occlusion => "ui.options.occlusion",
            Item::Grass => "ui.options.grass",
            Item::Water => "ui.options.water",
            Item::Shafts => "ui.options.shafts",
            Item::Ink => "ui.options.ink",
            Item::Geometry => "ui.options.geometry",
            Item::Music => "ui.options.music",
            Item::Effects => "ui.options.effects",
            Item::Voice => "ui.options.voice",
            Item::Sensitivity => "ui.options.sensitivity",
            Item::InvertY => "ui.options.invert_y",
            Item::Sprint => "ui.options.sprint",
            Item::DualSense => "ui.options.dualsense",
            Item::TouchButtons => "ui.options.touch_buttons",
            Item::TouchSize => "ui.options.touch_size",
            Item::TouchOpacity => "ui.options.touch_opacity",
            Item::Stick => "ui.options.stick",
            Item::Language => "ui.options.language",
            Item::ReducedMotion => "ui.reduced",
            Item::CameraMotion => "ui.options.camera_motion",
            Item::BodyPhysics => "ui.options.body_physics",
            Item::Costume => "wear.look",
            Item::Beanie => "wear.hat",
            Item::Choker => "wear.choker",
            Item::Stance => "wear.pose",
            Item::Subtitles => "ui.options.subtitles",
        }
    }
    /// One line about the selected option, where its name does not say it all.
    pub fn help(self) -> Option<&'static str> {
        Some(match self {
            Item::Fullscreen => "ui.help.fullscreen",
            Item::VSync => "ui.help.vsync",
            Item::FrameLimit => "ui.help.frame_limit",
            Item::ShowFps => "ui.help.show_fps",
            Item::Quality => "ui.help.quality",
            Item::Scale => "ui.help.scale",
            Item::Shadows => "ui.help.shadows",
            Item::Antialiasing => "ui.help.antialiasing",
            Item::Occlusion => "ui.help.occlusion",
            Item::Grass => "ui.help.grass",
            Item::Water => "ui.help.water",
            Item::Shafts => "ui.help.shafts",
            Item::Ink => "ui.help.ink",
            Item::Geometry => "ui.help.geometry",
            Item::Voice => "ui.help.voice",
            Item::DualSense => "ui.help.dualsense",
            Item::TouchButtons => "ui.help.touch_buttons",
            Item::Stick => "ui.help.stick",
            Item::Subtitles => "ui.help.subtitles",
            Item::CameraMotion => "ui.help.camera_motion",
            Item::BodyPhysics => "ui.help.body_physics",
            _ => return None,
        })
    }
    pub fn is_slider(self) -> bool {
        use Item::*;
        matches!(
            self,
            Scale | Music | Effects | Voice | Sensitivity | TouchSize | TouchOpacity
        )
    }
    /// Left and right change it.
    pub fn is_value(self) -> bool {
        self >= Item::Fullscreen
    }
}

/// A tab of the options page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Display,
    Graphics,
    Audio,
    Controls,
    Language,
}
impl Section {
    /// A phone has no window, and its screen always waits for the refresh: little is left to choose, on a single page.
    pub fn all(phone: bool) -> &'static [Section] {
        use Section::*;
        if phone {
            &[Graphics, Audio, Controls, Language]
        } else {
            &[Display, Graphics, Audio, Controls, Language]
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Section::Display => "ui.section.display",
            Section::Graphics => "ui.section.graphics",
            Section::Audio => "ui.section.audio",
            Section::Controls => "ui.section.controls",
            Section::Language => "ui.section.language",
        }
    }
    fn items(self, ctx: &Context) -> &'static [Item] {
        use Item::*;
        match self {
            Section::Display => &[Fullscreen, VSync, FrameLimit, ShowFps, Scale, Antialiasing],
            Section::Graphics if ctx.phone => &[Quality, Scale, FrameLimit, ShowFps, Water, Geometry, Ink],
            Section::Graphics => &[
                Quality,
                Geometry,
                Shadows,
                Occlusion,
                Grass,
                Water,
                Shafts,
                Ink,
            ],
            Section::Audio => &[Music, Effects, Voice],
            Section::Controls if ctx.touch => &[
                Sensitivity,
                InvertY,
                Sprint,
                TouchButtons,
                TouchSize,
                TouchOpacity,
                Stick,
            ],
            Section::Controls => &[Sensitivity, InvertY, Sprint, DualSense],
            Section::Language => &[Language, Subtitles, CameraMotion, ReducedMotion, BodyPhysics],
        }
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
    /// Room for the value beside its slider.
    pub fn reading(&self) -> f32 {
        // It also tells the resolution.
        if self.item == Item::Scale {
            190.0
        } else {
            74.0
        }
    }
    pub fn slider_track(&self) -> Rect {
        let v = self.value_rect();
        Rect {
            min: vec2(v.min.x + 8.0, v.min.y),
            max: vec2(v.max.x - self.reading(), v.max.y),
        }
    }
}

/// What decides which rows a screen has.
#[derive(Clone, Copy, Debug)]
pub struct Context {
    pub can_continue: bool,
    pub can_return_home: bool,
    /// The expedition map is open to this save.
    pub can_open_map: bool,
    pub slots: bool,
    pub returning: bool,
    pub starting_over: bool,
    pub can_exit: bool,
    /// The game is or has been played with fingers.
    pub touch: bool,
    pub phone: bool,
    /// Open tab of the options.
    pub section: Section,
}

const ROW: f32 = 50.0;
/// Options are dragged and tapped more precisely than buttons, so they stand further apart.
const OPTION_PITCH: f32 = 56.0;

/// Panel behind the options, controls and credits pages.
pub fn page_panel(w: f32, h: f32) -> Rect {
    Rect::centered(vec2(w * 0.5, h * 0.5 - 4.0), 880.0, 630.0)
}

/// The clothes page beside the model.
pub fn wardrobe_card(w: f32, h: f32) -> Rect {
    let r = page_panel(w, h);
    Rect::new(r.min.x, r.min.y + 100., 544., r.size().y - 100.)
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
        let c = vec2(w * 0.5, panel.max.y - 40.0);
        rows.push(Row {
            item: Back,
            rect: Rect::centered(c, 260.0, ROW),
        });
    };
    match screen {
        Screen::Play => vec![],
        Screen::Title => {
            let mut items = vec![NewGame, Options, Controls, Credits];
            if ctx.slots { items.insert(1, Slot); }
            if ctx.can_continue {
                items.insert(0, Continue);
            }
            if ctx.can_exit {
                items.push(Exit);
            }
            let top = h - 34.0 - ROW * items.len() as f32;
            column(&items, title_center(w), top.min(h * 0.5 + 58.0), 412.0)
        }
        Screen::Pause if ctx.returning => column(&[Back, SaveReturn], w * 0.5, h * 0.5 + 4.0, 420.0),
        Screen::Pause if ctx.starting_over => column(&[Back, SureStartOver], w * 0.5, h * 0.5 + 4.0, 420.0),
        Screen::Pause => {
            let mut items = vec![Resume];
            if ctx.can_open_map { items.push(Levels); }
            items.push(Restart);
            if ctx.can_return_home { items.extend([StartOver, ReturnMap]); }
            items.extend([Options, Controls, QuitToTitle]);
            column(&items, pause_center(w), h * 0.5 - 90.0, 400.0)
        }
        Screen::Options => {
            let left = panel.min.x + 45.0;
            let mut rows = vec![tabs(panel)];
            let top = rows[0].rect.max.y + 10.0;
            let items = ctx.section.items(ctx);
            // Above the help and "Back". Eight rows still fit a finger.
            let room = panel.max.y - 96.0 - top;
            let pitch = OPTION_PITCH.min((room / items.len() as f32).floor());
            rows.extend(items.iter().enumerate().map(|(i, item)| Row {
                item: *item,
                rect: Rect::new(
                    left,
                    top + i as f32 * pitch,
                    panel.size().x - 90.0,
                    ROW.min(pitch),
                ),
            }));
            back(&mut rows);
            rows
        }
        Screen::Wardrobe => {
            let x = panel.min.x + 28.;
            let mut rows: Vec<_> = [Costume, Stance, Choker, Beanie].into_iter().enumerate().map(|(i, item)| Row {
                item, rect: Rect::new(x, panel.center().y - 96. + i as f32 * 58., 487., ROW),
            }).collect();
            rows.push(Row { item: Back, rect: Rect::centered(vec2(x + 243., panel.max.y - 42.), 260., ROW) });
            rows
        }
        Screen::Controls => {
            let mut rows = vec![tabs(panel)];
            back(&mut rows);
            rows
        }
        Screen::Levels => vec![], // The atlas has its own spatial navigation.
        Screen::Credits => {
            let mut rows = vec![];
            back(&mut rows);
            rows
        }
        Screen::Dead => column(&[Restart, QuitToTitle], w * 0.5, h * 0.5 + 92.0, 440.0),
        Screen::Ending => column(&[Home], w * 0.5, h - 84.0, 410.0),
    }
}
fn tabs(panel: Rect) -> Row {
    let min = panel.min + vec2(60.0, 90.0);
    Row {
        item: Item::Tabs,
        rect: Rect::new(min.x, min.y, panel.size().x - 120.0, ROW),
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

    /// The pointer went down before and is still down.
    pub fn holding(&self) -> bool {
        self.was_down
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
        if i.page != 0 && rows[0].item == Item::Tabs {
            out.push(Command::Adjust(Item::Tabs, i.page));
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
        can_return_home: true,
        can_open_map: true,
        slots: true,
        returning: false,
        starting_over: false,
        can_exit: true,
        touch: true,
        phone: false,
        section: Section::Audio,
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
                Screen::Wardrobe,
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
    fn a_page_of_options_has_room_for_eight_rows() {
        let panel = page_panel(1280.0, 720.0);
        let rows = rows(Screen::Options, &CTX, 1280.0, 720.0);
        let room = panel.max.y - 96.0 - rows[1].rect.min.y;
        assert!((room / 8.0).floor() >= 48.0, "{room}");
        assert!(rows.last().unwrap().rect.min.y > panel.max.y - 96.0, "the help fits above the button");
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
