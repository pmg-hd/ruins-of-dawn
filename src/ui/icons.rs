//! Procedural icons: controls of the active device, action pictograms and collectables.
use super::{
    font::Fonts,
    paint::{Painter, Rect},
    text::{Align, sans},
    theme,
};
use crate::{
    i18n::t,
    input::{Action, Bindings, PadStyle, Source},
    types::*,
};
use sdl3::{
    gamepad::{Axis, Button},
    keyboard::{Keycode, Mod, Scancode},
    mouse::MouseButton,
};
use std::f32::consts::{PI, TAU};

/// What a `{name}` token in a text can show.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Icon {
    Move,
    Look,
    Do(Action),
}
impl Icon {
    pub const NAMES: &'static [(&'static str, Icon)] = &[
        ("move", Icon::Move),
        ("look", Icon::Look),
        ("jump", Icon::Do(Action::Jump)),
        ("interact", Icon::Do(Action::Interact)),
        ("grapple", Icon::Do(Action::Grapple)),
        ("dodge", Icon::Do(Action::Dodge)),
        ("fire", Icon::Do(Action::Fire)),
        ("aim", Icon::Do(Action::Aim)),
        ("melee", Icon::Do(Action::Melee)),
        ("kick", Icon::Do(Action::Kick)),
        ("guard", Icon::Do(Action::Guard)),
        ("slide", Icon::Do(Action::Slide)),
        ("sprint", Icon::Do(Action::Sprint)),
        ("heal", Icon::Do(Action::Heal)),
        ("walk", Icon::Do(Action::Walk)),
        ("crouch", Icon::Do(Action::Crouch)),
        ("lamp", Icon::Do(Action::Lamp)),
        ("weapon", Icon::Do(Action::SecondWeapon)),
        ("swap", Icon::Do(Action::SwapWeapon)),
        ("pause", Icon::Do(Action::Pause)),
        ("confirm", Icon::Do(Action::Confirm)),
        ("back", Icon::Do(Action::Back)),
        ("map", Icon::Do(Action::Map)),
    ];
    pub fn from_name(name: &str) -> Option<Icon> {
        Self::NAMES
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, i)| *i)
    }
}

/// Draws controls the way the current device names them.
#[derive(Clone, Copy)]
pub struct IconSet<'a> {
    pub bindings: &'a Bindings,
    pub device: Device,
    pub pad: PadStyle,
    /// Touch screen with only the useful buttons: firing aims, and prompts sit on the buttons themselves.
    pub minimal: bool,
}

const MOVE_KEYS: [Action; 4] = [
    Action::Forward,
    Action::Left,
    Action::Backward,
    Action::Right,
];

impl IconSet<'_> {
    #[cfg(test)]
    pub fn test() -> IconSet<'static> {
        static BINDINGS: std::sync::LazyLock<Bindings> =
            std::sync::LazyLock::new(Bindings::default);
        IconSet {
            bindings: &BINDINGS,
            device: Device::KeyboardMouse,
            pad: PadStyle::Xbox,
            minimal: false,
        }
    }

    /// On a touch screen walking is a gentle push of the stick.
    fn resolve(&self, icon: Icon) -> Icon {
        let gentle = icon == Icon::Do(Action::Walk) && self.device != Device::KeyboardMouse;
        if gentle { Icon::Move } else { icon }
    }
    pub fn width(&self, fonts: &Fonts, icon: Icon, h: f32) -> f32 {
        match (self.resolve(icon), self.device) {
            (Icon::Move, Device::KeyboardMouse) => {
                MOVE_KEYS
                    .iter()
                    .map(|a| self.action_width(fonts, *a, h) + h * 0.08)
                    .sum::<f32>()
                    - h * 0.08
            }
            (Icon::Move | Icon::Look, Device::Touch) => h * 1.1,
            (Icon::Look, Device::KeyboardMouse) => h * 1.5,
            (Icon::Move | Icon::Look, Device::Gamepad) => h,
            (Icon::Do(a), _) => self.action_width(fonts, a, h),
        }
    }
    fn action_width(&self, fonts: &Fonts, a: Action, h: f32) -> f32 {
        self.bindings
            .first(a, self.device)
            .map_or(h, |s| source_width(fonts, s, h))
    }

    /// `left` is the middle of the left edge; `h` the height.
    pub fn draw(&self, p: &mut Painter, icon: Icon, left: Vec2, h: f32) {
        let w = self.width(p.fonts, icon, h);
        let c = left + vec2(w * 0.5, 0.0);
        match (self.resolve(icon), self.device) {
            (Icon::Move, Device::KeyboardMouse) => {
                let mut x = left.x;
                for a in MOVE_KEYS {
                    let key = self.action_width(p.fonts, a, h);
                    self.action(p, a, vec2(x + key * 0.5, left.y), h);
                    x += key + h * 0.08;
                }
            }
            (Icon::Look, Device::KeyboardMouse) => {
                mouse(p, c, h, None);
                side_arrows(p, c, h * 0.62, h * 0.16, theme::IVORY);
            }
            (Icon::Move, Device::Gamepad) => stick(p, c, h, "L"),
            (Icon::Look, Device::Gamepad) => stick(p, c, h, "R"),
            (Icon::Move, Device::Touch) => {
                touch_button_base(p, c, h * 0.5, false);
                p.disc(c, h * 0.2, theme::IVORY);
            }
            (Icon::Look, Device::Touch) => {
                touch_button_base(p, c, h * 0.5, false);
                side_arrows(p, c, h * 0.27, h * 0.13, theme::IVORY);
                p.disc(c, h * 0.08, theme::IVORY);
            }
            (Icon::Do(Action::Sprint), Device::Touch) => touch_button(p, c, h * 0.5, Action::Sprint, false),
            (Icon::Do(a), _) => self.action(p, a, c, h),
        }
    }
    fn action(&self, p: &mut Painter, a: Action, c: Vec2, h: f32) {
        match self.bindings.first(a, self.device) {
            Some(Source::Key(k)) => key_cap(p, c, h, k),
            Some(Source::Mouse(b)) => mouse(p, c, h, Some(b)),
            Some(Source::Pad(b)) => pad_button(p, c, h, b, self.pad),
            Some(Source::Trigger(a)) => trigger(p, c, h, a, self.pad),
            Some(Source::Touch(a)) => touch_button(p, c, h * 0.5, a, false),
            // No button for it, as in touch menus: a dot that reads as "tap here".
            None => {
                touch_button_base(p, c, h * 0.5, false);
                p.disc(c, h * 0.16, theme::GOLD);
            }
        }
    }
}

/// Printed name of a key in the player's layout and language.
fn key_label(k: Scancode) -> String {
    let named = match k {
        Scancode::Space => "ui.key.space",
        Scancode::LShift | Scancode::RShift => "ui.key.shift",
        Scancode::LCtrl | Scancode::RCtrl => "ui.key.ctrl",
        Scancode::Return | Scancode::KpEnter => "ui.key.enter",
        Scancode::Escape => "ui.key.escape",
        Scancode::Backspace => "ui.key.backspace",
        Scancode::Tab => "ui.key.tab",
        Scancode::LAlt | Scancode::RAlt => "ui.key.alt",
        _ => {
            return Keycode::from_scancode(k, Mod::empty(), false)
                .map_or(k.name().into(), |c| c.name());
        }
    };
    t(named).to_owned()
}
fn key_style(h: f32) -> super::text::Style {
    sans(h * 0.56)
}
fn source_width(fonts: &Fonts, s: Source, h: f32) -> f32 {
    match s {
        Source::Key(k) => (fonts.width(&key_style(h), &key_label(k)) + h * 0.62).max(h),
        Source::Mouse(_) => h * 0.72,
        Source::Trigger(_) | Source::Pad(Button::LeftShoulder | Button::RightShoulder) => h * 1.32,
        Source::Pad(Button::Back) => h * 1.65,
        Source::Pad(_) | Source::Touch(_) => h,
    }
}

fn plate(p: &mut Painter, r: Rect, radius: f32) {
    let (top, bottom) = (theme::mix(theme::NIGHT, theme::MIST, 0.22), theme::NIGHT);
    p.rounded(r, radius, |v| {
        theme::mix(top, bottom, (v.y - r.min.y) / r.size().y).with_w(0.92)
    });
}

fn key_cap(p: &mut Painter, c: Vec2, h: f32, k: Scancode) {
    let r = Rect::centered(c, source_width(p.fonts, Source::Key(k), h), h);
    plate(p, r, h * 0.2);
    let lip = [
        vec2(r.min.x + h * 0.22, r.max.y - h * 0.13),
        vec2(r.max.x - h * 0.22, r.max.y - h * 0.13),
    ];
    p.line(lip[0], lip[1], h * 0.05, theme::MIST.with_w(0.45));
    p.rounded_outline(r, h * 0.2, h * 0.05, theme::IVORY.with_w(0.85));
    p.text(
        c - vec2(0.0, h * 0.04),
        Align::Center,
        &key_style(h),
        &key_label(k),
    );
}

fn mouse(p: &mut Painter, c: Vec2, h: f32, button: Option<MouseButton>) {
    let r = Rect::centered(c, h * 0.66, h * 0.98);
    let radius = h * 0.32;
    plate(p, r, radius);
    let side = match button {
        Some(MouseButton::Left) => -1.0,
        Some(MouseButton::Right) => 1.0,
        _ => 0.0,
    };
    let split = c.y - h * 0.08;
    if side != 0.0 {
        // Quarter of the shell: a corner arc closed through the middle of the mouse.
        let corner = vec2(c.x + side * (h * 0.33 - radius), r.min.y + radius);
        let mut points = vec![vec2(c.x, split), vec2(c.x + side * h * 0.33, split)];
        points.extend((0..=8).map(|i| {
            let a = i as f32 / 8.0 * PI * 0.5;
            corner + vec2(side * a.cos(), -a.sin()) * radius
        }));
        if side < 0.0 {
            points.reverse();
        }
        points.reverse();
        p.fill(&points, theme::GOLD);
    }
    let line = theme::IVORY.with_w(0.85);
    p.rounded_outline(r, radius, h * 0.05, line);
    p.line(vec2(r.min.x, split), vec2(r.max.x, split), h * 0.04, line);
    p.line(vec2(c.x, r.min.y), vec2(c.x, split), h * 0.04, line);
}

fn side_arrows(p: &mut Painter, c: Vec2, distance: f32, size: f32, color: Vec4) {
    for side in [-1.0, 1.0] {
        let tip = c + vec2(side * (distance + size * 0.5), 0.0);
        let back = tip.x - side * size;
        let points = [vec2(back, tip.y - size), tip, vec2(back, tip.y + size)];
        p.stroke(&points, false, size * 0.42, |_| color);
    }
}

fn stick(p: &mut Painter, c: Vec2, h: f32, name: &str) {
    p.disc(c, h * 0.48, theme::NIGHT.with_w(0.9));
    p.ring(c, h * 0.46, h * 0.05, theme::IVORY.with_w(0.85));
    p.ring(c, h * 0.32, h * 0.04, theme::MIST.with_w(0.5));
    p.text(c, Align::Center, &sans(h * 0.46), name);
}

/// Names engraved on the hardware, which no manufacturer translates.
fn pad_label(b: Button, style: PadStyle) -> &'static str {
    let names = match b {
        Button::South => ["A", "", "B"],
        Button::East => ["B", "", "A"],
        Button::West => ["X", "", "Y"],
        Button::North => ["Y", "", "X"],
        Button::LeftShoulder => ["LB", "L1", "L"],
        Button::RightShoulder => ["RB", "R1", "R"],
        Button::Back => ["View", "Share", "-"],
        Button::LeftStick => ["LS", "L3", "LS"],
        Button::RightStick => ["RS", "R3", "RS"],
        _ => ["", "", ""],
    };
    names[style as usize]
}
fn pad_button(p: &mut Painter, c: Vec2, h: f32, b: Button, style: PadStyle) {
    match b {
        Button::DPadUp | Button::DPadDown | Button::DPadLeft | Button::DPadRight => {
            dpad(p, c, h, b)
        }
        Button::Back => {
            let r = Rect::centered(c, h * 1.6, h * 0.82);
            plate(p, r, h * 0.25);
            p.rounded_outline(r, h * 0.25, h * 0.05, theme::IVORY.with_w(0.85));
            p.text(c, Align::Center, &sans(h * 0.44), pad_label(b, style));
        }
        Button::Start => {
            p.disc(c, h * 0.48, theme::NIGHT.with_w(0.9));
            p.ring(c, h * 0.46, h * 0.05, theme::IVORY.with_w(0.85));
            for y in [-0.14, 0.0, 0.14] {
                p.line(
                    c + vec2(-0.18, y) * h,
                    c + vec2(0.18, y) * h,
                    h * 0.07,
                    theme::IVORY,
                );
            }
        }
        Button::LeftShoulder | Button::RightShoulder => {
            shoulder(p, c, h, pad_label(b, style), 0.22)
        }
        Button::South | Button::East | Button::West | Button::North => {
            face_button(p, c, h, b, style)
        }
        _ => stick(p, c, h, pad_label(b, style)),
    }
}
fn face_button(p: &mut Painter, c: Vec2, h: f32, b: Button, style: PadStyle) {
    let tint = match b {
        Button::South => theme::HEALTH,
        Button::East => theme::DANGER,
        Button::West => theme::GEM,
        _ => theme::WARNING,
    };
    p.disc(c, h * 0.48, theme::NIGHT.with_w(0.92));
    p.ring(c, h * 0.46, h * 0.06, tint);
    if style != PadStyle::PlayStation {
        p.text(
            c,
            Align::Center,
            &sans(h * 0.58).color(theme::mix(tint, theme::IVORY, 0.35)),
            pad_label(b, style),
        );
        return;
    }
    let (r, w) = (h * 0.2, h * 0.075);
    let shape = |sides: usize, turn: f32| -> Vec<Vec2> {
        (0..sides)
            .map(|i| c + Vec2::from_angle(turn + i as f32 * TAU / sides as f32) * r * 1.15)
            .collect()
    };
    match b {
        Button::South => {
            p.capsule(c - r * 0.8, c + r * 0.8, w, tint);
            p.capsule(c + vec2(r, -r) * 0.8, c + vec2(-r, r) * 0.8, w, tint);
        }
        Button::East => p.ring(c, r, w, tint),
        Button::West => p.stroke(&shape(4, PI * 0.25), true, w, |_| tint),
        _ => p.stroke(&shape(3, -PI * 0.5), true, w, |_| tint),
    }
}
fn dpad(p: &mut Painter, c: Vec2, h: f32, b: Button) {
    let (arm, half) = (h * 0.47, h * 0.165);
    p.fill(&plus_points(c, arm, half), theme::NIGHT.with_w(0.9));
    p.stroke(&plus_points(c, arm, half), true, h * 0.045, |_| {
        theme::IVORY.with_w(0.85)
    });
    let dir = match b {
        Button::DPadUp => vec2(0.0, -1.0),
        Button::DPadDown => vec2(0.0, 1.0),
        Button::DPadLeft => vec2(-1.0, 0.0),
        _ => vec2(1.0, 0.0),
    };
    let side = vec2(-dir.y, dir.x);
    let tip = c + dir * arm * 0.86;
    let base = c + dir * arm * 0.4;
    p.fill(
        &[tip, base + side * half * 0.8, base - side * half * 0.8],
        theme::GOLD,
    );
}
fn shoulder(p: &mut Painter, c: Vec2, h: f32, label: &str, radius: f32) {
    let r = Rect::centered(c, h * 1.26, h * 0.8);
    plate(p, r, h * radius);
    p.rounded_outline(r, h * radius, h * 0.05, theme::IVORY.with_w(0.85));
    p.text(c, Align::Center, &sans(h * 0.5), label);
}
fn trigger(p: &mut Painter, c: Vec2, h: f32, a: Axis, style: PadStyle) {
    let names = if a == Axis::TriggerLeft {
        ["LT", "L2", "ZL"]
    } else {
        ["RT", "R2", "ZR"]
    };
    shoulder(p, c, h, names[style as usize], 0.38);
}

fn touch_button_base(p: &mut Painter, c: Vec2, r: f32, pressed: bool) {
    let fill = if pressed {
        theme::GOLD_BRIGHT.with_w(0.85)
    } else {
        theme::NIGHT.with_w(0.46)
    };
    p.disc(c, r, fill);
    let line = if pressed {
        theme::GOLD
    } else {
        theme::IVORY.with_w(0.62)
    };
    p.ring(c, r * 0.97, (r * 0.05).max(1.0), line);
}
/// Round on-screen button with the pictogram of its action.
pub fn touch_button(p: &mut Painter, c: Vec2, r: f32, a: Action, pressed: bool) {
    touch_button_base(p, c, r, pressed);
    pictogram(
        p,
        c,
        r * 0.72,
        a,
        if pressed { theme::NIGHT } else { theme::IVORY },
    );
}

/// Button that lets the full focus loose: the star of its gauge.
pub fn burst_button(p: &mut Painter, c: Vec2, r: f32, pressed: bool) {
    touch_button_base(p, c, r, pressed);
    let color = if pressed {
        theme::NIGHT
    } else {
        p.glow(c, Vec2::splat(r * 1.1), theme::AETHER.with_w(0.35));
        theme::AETHER
    };
    p.star(c, r * 0.62, 0.0, color);
    p.star(c, r * 0.36, TAU / 8.0, color);
}

/// Maps the unit square around an icon to the screen.
struct Pen<'p, 'a> {
    p: &'p mut Painter<'a>,
    c: Vec2,
    r: f32,
    color: Vec4,
}
impl Pen<'_, '_> {
    fn at(&self, (x, y): (f32, f32)) -> Vec2 {
        self.c + vec2(x, y) * self.r
    }
    fn bar(&mut self, a: (f32, f32), b: (f32, f32), w: f32) {
        self.p
            .capsule(self.at(a), self.at(b), w * self.r, self.color);
    }
    fn path(&mut self, points: &[(f32, f32)], closed: bool, w: f32) {
        let points: Vec<_> = points.iter().map(|v| self.at(*v)).collect();
        self.p.stroke(&points, closed, w * self.r, |_| self.color);
    }
    fn shape(&mut self, points: &[(f32, f32)]) {
        let points: Vec<_> = points.iter().map(|v| self.at(*v)).collect();
        self.p.fill(&points, self.color);
    }
    fn arc(&mut self, c: (f32, f32), r: f32, from: f32, to: f32, w: f32) {
        let color = self.color;
        self.p.arc(
            self.at(c),
            r * self.r,
            from.to_radians(),
            to.to_radians(),
            w * self.r,
            |_| color,
        );
    }
    fn star(&mut self, c: (f32, f32), r: f32) {
        self.p.star(self.at(c), r * self.r, 0.0, self.color);
    }
}

pub fn pictogram(p: &mut Painter, c: Vec2, r: f32, a: Action, color: Vec4) {
    let pen = &mut Pen { p, c, r, color };
    match a {
        Action::Jump => {
            pen.path(&[(-0.5, 0.0), (0.0, -0.5), (0.5, 0.0)], false, 0.17);
            pen.path(&[(-0.5, 0.52), (0.0, 0.02), (0.5, 0.52)], false, 0.17);
        }
        Action::Crouch => {
            pen.path(&[(-0.5, -0.5), (0.0, 0.0), (0.5, -0.5)], false, 0.17);
            pen.bar((-0.5, 0.45), (0.5, 0.45), 0.16);
        }
        Action::Dodge => {
            pen.path(&[(0.0, -0.5), (0.45, 0.0), (0.0, 0.5)], false, 0.17);
            pen.path(&[(-0.42, -0.5), (0.03, 0.0), (-0.42, 0.5)], false, 0.17);
            pen.bar((-0.72, 0.0), (-0.45, 0.0), 0.12);
        }
        Action::Interact => hand(pen),
        Action::Grapple => hook(pen),
        Action::Fire | Action::FirstWeapon => pistol(pen),
        Action::SecondWeapon => blunderbuss(pen),
        Action::SwapWeapon => {
            pen.path(&[(-0.55, -0.24), (0.5, -0.24), (0.22, -0.52)], false, 0.14);
            pen.path(&[(0.55, 0.24), (-0.5, 0.24), (-0.22, 0.52)], false, 0.14);
        }
        Action::Aim => {
            pen.arc((0.0, 0.0), 0.46, 0.0, 360.0, 0.12);
            for (x, y) in [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)] {
                pen.bar((x * 0.3, y * 0.3), (x * 0.72, y * 0.72), 0.12);
            }
        }
        Action::Melee => fist(pen),
        Action::Kick => boot(pen),
        Action::Guard => {
            pen.path(&[(0.0, -0.64), (0.49, -0.42), (0.43, 0.19), (0.0, 0.60), (-0.43, 0.19), (-0.49, -0.42)], true, 0.11);
            pen.star((0.0, -0.08), 0.31);
        }
        Action::Slide => {
            pen.bar((-0.51, 0.43), (0.64, 0.43), 0.1);
            pen.bar((-0.45, -0.25), (-0.08, 0.18), 0.18);
            pen.bar((-0.08, 0.18), (0.52, 0.18), 0.14);
            pen.path(&[(-0.08, 0.16), (0.18, -0.20), (0.42, 0.17)], false, 0.12);
            pen.bar((-0.54, -0.48), (-0.53, -0.47), 0.29);
        }
        Action::Sprint => {
            for x in [-0.48, 0.03] {
                pen.path(&[(x, -0.5), (x + 0.38, 0.0), (x - 0.23, 0.5)], false, 0.21);
            }
        }
        Action::Heal => {
            let points = plus_points(pen.c, pen.r * 0.62, pen.r * 0.21);
            pen.p.fill(&points, color);
        }
        Action::Lamp => lantern(pen),
        Action::Walk => {
            for (x, y) in [(-0.26, 0.2), (0.26, -0.2)] {
                pen.bar((x, y - 0.12), (x, y + 0.04), 0.3);
                pen.bar((x, y + 0.36), (x, y + 0.38), 0.24);
            }
        }
        Action::Pause => {
            pen.bar((-0.2, -0.36), (-0.2, 0.36), 0.2);
            pen.bar((0.2, -0.36), (0.2, 0.36), 0.2);
        }
        Action::Confirm => pen.path(&[(-0.5, 0.02), (-0.12, 0.4), (0.52, -0.36)], false, 0.17),
        _ => pen.path(&[(0.2, -0.5), (-0.3, 0.0), (0.2, 0.5)], false, 0.17),
    }
}

fn hand(pen: &mut Pen) {
    for (x, top) in [(-0.25, -0.44), (-0.07, -0.62), (0.12, -0.58), (0.3, -0.38)] {
        pen.bar((x, 0.1), (x * 1.12, top), 0.15);
    }
    pen.bar((-0.22, 0.3), (-0.55, -0.02), 0.16);
    pen.bar((-0.06, 0.28), (0.1, 0.28), 0.56);
}
/// Raised, seen from the front.
fn fist(pen: &mut Pen) {
    for x in [-0.51, -0.17, 0.17, 0.51] {
        pen.bar((x, -0.48), (x, -0.12), 0.27);
    }
    pen.bar((-0.45, 0.23), (0.15, 0.23), 0.28);
    pen.bar((0.49, 0.15), (0.49, 0.32), 0.28);
    pen.shape(&[(-0.36, 0.51), (0.45, 0.51), (0.36, 0.90), (-0.30, 0.90)]);
}
/// A boot in full swing.
fn boot(pen: &mut Pen) {
    pen.shape(&[(-0.68, -0.55), (-0.26, -0.74), (0.05, -0.13), (0.10, 0.20), (-0.21, 0.55)]);
    pen.shape(&[(0.05, -0.13), (0.46, -0.10), (0.69, 0.02), (0.74, 0.13), (-0.21, 0.55)]);
    pen.bar((-0.07, 0.73), (0.79, 0.35), 0.17);
    pen.bar((-0.98, 0.16), (-0.72, 0.16), 0.12);
    pen.bar((-0.92, 0.50), (-0.60, 0.50), 0.12);
}
fn hook(pen: &mut Pen) {
    pen.arc((0.0, -0.58), 0.13, 0.0, 360.0, 0.1);
    pen.bar((0.0, -0.4), (0.0, 0.5), 0.13);
    pen.arc((0.0, 0.04), 0.5, 10.0, 170.0, 0.13);
    for side in [-1.0, 1.0] {
        pen.shape(&[(side * 0.72, 0.2), (side * 0.52, -0.16), (side * 0.3, 0.16)]);
    }
}
fn pistol(pen: &mut Pen) {
    pen.shape(&[
        (-0.7, -0.42),
        (0.55, -0.42),
        (0.62, -0.3),
        (0.62, -0.08),
        (-0.7, -0.08),
    ]);
    pen.shape(&[(0.16, -0.12), (0.56, -0.12), (0.72, 0.5), (0.36, 0.5)]);
    pen.arc((0.08, 0.02), 0.2, 20.0, 190.0, 0.09);
}
/// Short, with a mouth like a bell.
fn blunderbuss(pen: &mut Pen) {
    pen.shape(&[(-0.86, -0.46), (-0.5, -0.24), (0.3, -0.22), (0.3, 0.04), (-0.5, 0.02), (-0.86, 0.22)]);
    pen.shape(&[(0.2, -0.2), (0.5, -0.12), (0.86, 0.36), (0.6, 0.52), (0.24, 0.08)]);
    pen.arc((0.12, 0.12), 0.16, 10.0, 180.0, 0.08);
}
/// The same for the number of loads.
pub fn load(p: &mut Painter, c: Vec2, r: f32) {
    let r = r * 1.15;
    for k in 0..8 {
        let way = Vec2::from_angle(k as f32 * TAU / 8.0) * 1.6;
        blunderbuss(&mut Pen { p, c: c + way, r, color: vec4(0.05, 0.06, 0.12, 1.0) });
    }
    blunderbuss(&mut Pen { p, c, r, color: theme::GOLD });
}
fn lantern(pen: &mut Pen) {
    pen.arc((0.0, -0.36), 0.24, 180.0, 360.0, 0.1);
    pen.bar((-0.34, -0.32), (0.34, -0.32), 0.12);
    pen.path(
        &[(-0.28, -0.3), (0.28, -0.3), (0.38, 0.52), (-0.38, 0.52)],
        true,
        0.11,
    );
    pen.star((0.0, 0.14), 0.3);
}

fn plus_points(c: Vec2, arm: f32, half: f32) -> [Vec2; 12] {
    let quarter = [vec2(half, -arm), vec2(half, -half), vec2(arm, -half)];
    std::array::from_fn(|i| {
        let q = quarter[i % 3];
        c + (0..i / 3).fold(q, |v, _| vec2(-v.y, v.x))
    })
}

/// Aether crystal.
pub fn leaf(p: &mut Painter, c: Vec2, r: f32, color: Vec4) {
    // From the tip along one side to the stem and back along the other.
    let axis = Vec2::from_angle(-PI * 0.25);
    let edge = |t: f32, side: f32| {
        let bulge = (PI * t.powf(0.8)).sin() * 0.52 * side;
        c + (axis * (1.0 - 2.0 * t) + axis.perp() * bulge) * r
    };
    let there = (0..=10).map(|i| edge(i as f32 / 10.0, 1.0));
    let back = (1..10).rev().map(|i| edge(i as f32 / 10.0, -1.0));
    p.polygon(&there.chain(back).collect::<Vec<_>>(), |_| color);
    p.line(
        c + axis * r * 0.55,
        c - axis * r * 1.35,
        r * 0.13,
        theme::mix(color, theme::NIGHT, 0.6),
    );
}
pub fn gem(p: &mut Painter, c: Vec2, r: f32) {
    let at = |x: f32, y: f32| c + vec2(x, y) * r;
    let (top, bottom) = (at(0.0, -1.0), at(0.0, 1.0));
    let (left, right) = (at(-0.62, -0.12), at(0.62, -0.12));
    let light = theme::mix(theme::GEM, Vec4::ONE, 0.55);
    let dark = theme::mix(theme::GEM, theme::NIGHT, 0.35);
    p.fill(&[top, right, bottom, left], theme::GEM);
    p.fill(&[top, at(0.12, -0.05), left], light);
    p.fill(&[right, bottom, at(0.12, -0.05)], dark);
    p.stroke(&[top, right, bottom, left], true, r * 0.09, |_| {
        theme::IVORY.with_w(0.75)
    });
}
/// Little golden sun, like the hidden ones in the level.
pub fn secret(p: &mut Painter, c: Vec2, r: f32) {
    p.disc(c, r * 0.46, theme::GOLD_BRIGHT);
    p.ring(c, r * 0.46, r * 0.1, theme::GOLD_DEEP);
    for i in 0..8 {
        let dir = Vec2::from_angle(i as f32 * TAU / 8.0);
        let (from, to) = (
            c + dir * r * 0.62,
            c + dir * r * if i % 2 == 0 { 1.08 } else { 0.86 },
        );
        let side = dir.perp() * r * 0.17;
        p.fill(&[from - side, to, from + side], theme::GOLD);
    }
}
/// The dark rim keeps the pale case apart from clouds and sunlit stone.
pub fn medkit(p: &mut Painter, c: Vec2, r: f32, full: bool) {
    let body = Rect::centered(c + vec2(0.0, r * 0.12), r * 1.7, r * 1.3);
    let rim = r * 0.17;
    if !full {
        p.rounded_outline(body, r * 0.3, r * 0.12 + rim * 1.4, theme::ABYSS.with_w(0.6));
        p.rounded_outline(body, r * 0.3, r * 0.12, theme::IVORY.with_w(0.65));
        return;
    }
    let handle = [(-0.34, -0.5), (-0.34, -0.82), (0.34, -0.82), (0.34, -0.5)].map(|(x, y)| c + vec2(x, y) * r);
    p.stroke(&handle, false, r * 0.16 + rim * 2.0, |_| theme::ABYSS);
    p.rounded(body.grow(rim), r * 0.3 + rim, |_| theme::ABYSS);
    p.stroke(&handle, false, r * 0.16, |_| theme::IVORY);
    p.rounded(body, r * 0.3, |_| theme::IVORY);
    p.fill(
        &plus_points(body.center(), r * 0.44, r * 0.15),
        theme::DANGER,
    );
}
pub fn heart(p: &mut Painter, c: Vec2, r: f32, color: Vec4) {
    let points: [Vec2; 28] = std::array::from_fn(|i| {
        let a = i as f32 * TAU / 28.0;
        let y = 13.0 * a.cos() - 5.0 * (2.0 * a).cos() - 2.0 * (3.0 * a).cos() - (4.0 * a).cos();
        c + vec2(16.0 * a.sin().powi(3), -y - 1.5) * r / 16.0
    });
    p.fill(&points, color);
}
