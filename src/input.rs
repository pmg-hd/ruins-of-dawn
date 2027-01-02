//! Keyboard, mouse, gamepad and touch -> `Input`.
//!
//! Every physical control is a `Source`; `Bindings` maps sources to actions, so rebinding is a table edit.
//! Edges are latched between polls: a tap shorter than a frame still yields one held frame.
use crate::{
    dualsense::{Feel, Link},
    types::*,
    ui::{
        thumbs::{Cue, Thumbs},
        touch::{self, Buttons, Layout, Situation},
    },
};
use sdl3::{
    event::{Event as Sdl, WindowEvent},
    gamepad::{Axis, Button, Gamepad, GamepadType},
    joystick::{ConnectionState, JoystickId},
    keyboard::Scancode,
    mouse::MouseButton,
};

/// Radians per mouse count, before the player's sensitivity setting.
const MOUSE_SPEED: f32 = 0.0021;
/// Radians per second with the right stick fully deflected (yaw, pitch).
const PAD_LOOK_SPEED: Vec2 = Vec2::new(2.9, 1.9);
/// Extra turn speed reached after holding the stick at the edge.
const PAD_LOOK_BOOST: f32 = 0.7;
const PAD_AIM_SLOWDOWN: f32 = 0.55;
/// Radians per virtual pixel of a slow camera drag.
const TOUCH_LOOK_SPEED: f32 = 0.0052;
const DEAD_ZONE: f32 = 0.16;
/// Most sticks never reach a perfect 1.0.
const OUTER_ZONE: f32 = 0.95;
const TRIGGER_ON: f32 = 0.35;
const NAV_THRESHOLD: f32 = 0.55;
const NAV_DELAY: f32 = 0.38;
const NAV_REPEAT: f32 = 0.11;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Forward,
    Backward,
    Left,
    Right,
    Jump,
    Interact,
    Grapple,
    Dodge,
    Fire,
    Aim,
    /// Fists. Together with `Kick` they make the combos, see `combat::moves`.
    Melee,
    Kick,
    Guard,
    Slide,
    Sprint,
    Heal,
    Walk,
    Crouch,
    Lamp,
    FirstWeapon,
    SecondWeapon,
    SwapWeapon,
    Pause,
    Confirm,
    Back,
    NavUp,
    NavDown,
    NavLeft,
    NavRight,
    PrevTab,
    NextTab,
    /// The expedition map, from the pause menu or straight from the keyboard.
    Map,
}
impl Action {
    pub const COUNT: usize = Action::Map as usize + 1;
    pub const ALL: [Action; Action::COUNT] = {
        use Action::*;
        [
            Forward, Backward, Left, Right, Jump, Interact, Grapple, Dodge, Fire, Aim, Melee, Kick, Guard, Slide, Sprint, Heal,
            Walk, Crouch, Lamp, FirstWeapon, SecondWeapon, SwapWeapon, Pause, Confirm, Back, NavUp, NavDown, NavLeft, NavRight, PrevTab,
            NextTab, Map,
        ]
    };
    fn is_direction(self) -> bool {
        (self as usize) <= Action::Right as usize
    }
    /// Actions that only exist while playing.
    fn is_gameplay(self) -> bool {
        (self as usize) < Action::Pause as usize
    }
}

/// One physical control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Key(Scancode),
    Mouse(MouseButton),
    Pad(Button),
    /// Analog trigger used as a button.
    Trigger(Axis),
    /// On-screen button.
    Touch(Action),
}
impl Source {
    pub fn device(self) -> Device {
        match self {
            Source::Key(_) | Source::Mouse(_) => Device::KeyboardMouse,
            Source::Pad(_) | Source::Trigger(_) => Device::Gamepad,
            Source::Touch(_) => Device::Touch,
        }
    }
}

/// Which source triggers which action. Several sources may share an action and the other way round.
#[derive(Clone, Debug)]
pub struct Bindings(Vec<(Action, Source)>);
impl Default for Bindings {
    fn default() -> Self {
        use {Action::*, Button as B, MouseButton as M, Scancode as K};
        let keys = [
            (Forward, K::W),
            (Backward, K::S),
            (Left, K::A),
            (Right, K::D),
            (Forward, K::Up),
            (Backward, K::Down),
            (Left, K::Left),
            (Right, K::Right),
            (Jump, K::Space),
            (Interact, K::E),
            (Grapple, K::R),
            (Dodge, K::LCtrl),
            (Dodge, K::RCtrl),
            (Sprint, K::LShift),
            (Sprint, K::RShift),
            (Slide, K::C),
            (Melee, K::F),
            (Kick, K::G),
            (Guard, K::Q),
            (Heal, K::H),
            (Walk, K::Z),
            (Crouch, K::X),
            (Lamp, K::L),
            (FirstWeapon, K::_1),
            (SecondWeapon, K::_2),
            (FirstWeapon, K::Kp1),
            (SecondWeapon, K::Kp2),
            (Pause, K::Escape),
            (Pause, K::P),
            (Pause, K::AcBack),
            (Confirm, K::Return),
            (Confirm, K::Space),
            (Confirm, K::E),
            (Confirm, K::KpEnter),
            (Back, K::Escape),
            (Back, K::Backspace),
            (Back, K::AcBack),
            (NavUp, K::W),
            (NavDown, K::S),
            (NavLeft, K::A),
            (NavRight, K::D),
            (NavUp, K::Up),
            (NavDown, K::Down),
            (NavLeft, K::Left),
            (NavRight, K::Right),
            (PrevTab, K::PageUp),
            (NextTab, K::PageDown),
            (NextTab, K::Tab),
            (Map, K::M),
        ];
        let pad = [
            (Jump, B::South),
            (Dodge, B::East),
            (Interact, B::West),
            // Shared with `Interact`: `Game::sort_hands` decides by what is in front of her.
            (Melee, B::West),
            (Kick, B::North),
            (Grapple, B::RightShoulder),
            (Guard, B::LeftShoulder),
            (Sprint, B::LeftStick),
            (Slide, B::RightStick),
            (Heal, B::DPadUp),
            (Crouch, B::DPadDown),
            (Lamp, B::Back),
            (FirstWeapon, B::DPadLeft),
            (SecondWeapon, B::DPadRight),
            (Pause, B::Start),
            (Confirm, B::South),
            (Back, B::East),
            (NavUp, B::DPadUp),
            (NavDown, B::DPadDown),
            (NavLeft, B::DPadLeft),
            (NavRight, B::DPadRight),
            (PrevTab, B::LeftShoulder),
            (NextTab, B::RightShoulder),
            // The lamp uses it while playing.
            (Map, B::Back),
        ];
        let mut all = vec![
            (Fire, Source::Mouse(M::Left)),
            (Aim, Source::Mouse(M::Right)),
            (Fire, Source::Trigger(Axis::TriggerRight)),
            (Aim, Source::Trigger(Axis::TriggerLeft)),
        ];
        all.extend(keys.map(|(a, k)| (a, Source::Key(k))));
        all.extend([(Melee, Source::Mouse(M::X1)), (Guard, Source::Mouse(M::X2)), (Grapple, Source::Mouse(M::Middle))]);
        all.extend(pad.map(|(a, b)| (a, Source::Pad(b))));
        all.extend(
            touch::FULL
                .iter()
                .map(|b| (b.action, Source::Touch(b.action))),
        );
        Self(all)
    }
}
impl Bindings {
    pub fn sources(&self, action: Action) -> impl Iterator<Item = Source> + '_ {
        self.0
            .iter()
            .filter(move |(a, _)| *a == action)
            .map(|(_, s)| *s)
    }
    /// Main control of an action on a device, for prompts and the controls page.
    pub fn first(&self, action: Action, device: Device) -> Option<Source> {
        self.sources(action).find(|s| s.device() == device)
    }
    /// Makes `source` the main control of `action`. Another gameplay action that used it is left unbound.
    pub fn rebind(&mut self, action: Action, source: Source) {
        let device = source.device();
        self.0
            .retain(|(a, s)| !(*a == action && s.device() == device));
        self.0
            .retain(|(a, s)| !(a.is_gameplay() && action.is_gameplay() && *s == source));
        self.0.push((action, source));
    }
}

/// Which set of face button names to draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PadStyle {
    #[default]
    Xbox,
    PlayStation,
    Nintendo,
}
impl PadStyle {
    fn of(pad: &Gamepad) -> Self {
        use GamepadType as T;
        match pad.r#type() {
            T::PS3 | T::PS4 | T::PS5 => PadStyle::PlayStation,
            T::NintendoSwitchPro
            | T::NintendoSwitchJoyconLeft
            | T::NintendoSwitchJoyconRight
            | T::NintendoSwitchJoyconPair => PadStyle::Nintendo,
            _ => PadStyle::Xbox,
        }
    }
}

/// What the interface needs besides `Input`: touch controls, menu pointer and screen density.
#[derive(Clone, Debug, Default)]
pub struct TouchView {
    /// The touch controls are in use.
    pub active: bool,
    /// Stick centre and position, in virtual pixels.
    pub stick: Option<(Vec2, Vec2)>,
    pub layout: Layout,
    pub buttons: Buttons,
    /// A tap on the attack button would kick.
    pub near: bool,
    /// Mouse or menu finger in virtual pixels, and whether it is pressing.
    pub pointer: Option<(Vec2, bool)>,
    /// Logarithmic zoom requested by the wheel or two menu fingers this frame.
    pub zoom: f32,
    pub pinching: bool,
    pub pad: PadStyle,
    /// Height of the window in physical pixels; 0 = unknown.
    pub height_px: u32,
}

/// Radial dead zone rescaled to 0..1, then a power curve for fine control near the centre.
fn shape_stick(raw: Vec2, exponent: f32) -> Vec2 {
    let len = raw.length();
    if len <= DEAD_ZONE {
        return Vec2::ZERO;
    }
    let amount = ((len - DEAD_ZONE) / (OUTER_ZONE - DEAD_ZONE)).min(1.0);
    raw / len * amount.powf(exponent)
}

/// Turns a held direction into menu steps: one at once, then repeats after a pause.
#[derive(Default)]
struct Repeater {
    dir: Vec2,
    wait: f32,
}
impl Repeater {
    fn step(&mut self, dir: Vec2, dt: f32) -> Vec2 {
        if dir != self.dir {
            self.dir = dir;
            self.wait = NAV_DELAY;
            return dir;
        }
        self.wait -= dt;
        if dir == Vec2::ZERO || self.wait > 0.0 {
            return Vec2::ZERO;
        }
        self.wait += NAV_REPEAT;
        dir
    }
}

pub struct InputState {
    pub bindings: Bindings,
    /// What a thumb could do right now, see `Game::situation`; the next `poll` shows the buttons for it.
    pub situation: Option<Situation>,
    /// Physical pixels per unit of the mouse position. Some systems count the mouse in larger units on dense screens.
    pub density: f32,
    device: Device,
    /// Virtual width; the virtual height is always 720.
    width: f32,
    height_px: u32,
    down: Vec<Source>,
    /// Pressed since the last poll, even if already released.
    hits: Vec<Source>,
    held: [bool; Action::COUNT],
    /// Held since before the screen changed: ignored until released, so that choosing
    /// "Resume" with the jump button does not also jump.
    stale: [bool; Action::COUNT],
    gameplay: bool,
    mouse: Vec2,
    pointer: Option<Vec2>,
    pointer_down: bool,
    pointer_hit: bool,
    pointer_shown: bool,
    axes: [f32; 6],
    look_edge: f32,
    /// The left stick is still pushed from playing and does not choose in the new menu.
    nav_held: bool,
    nav: Repeater,
    pad_crouch: bool,
    thumbs: Thumbs,
    /// Finger that points at a menu.
    pointing: Option<u64>,
    second_pointer: Option<(u64, Vec2)>,
    zoom: f32,
    zoom_shown: f32,
    pads: Vec<(JoystickId, Gamepad)>,
    links: Vec<(JoystickId, Link)>,
    pad_style: PadStyle,
    pad_system: Option<sdl3::GamepadSubsystem>,
    cursor: Option<sdl3::mouse::MouseUtil>,
}

impl Default for InputState {
    fn default() -> Self {
        Self {
            bindings: Bindings::default(),
            situation: None,
            density: 1.0,
            device: if cfg!(target_os = "android") {
                Device::Touch
            } else {
                Device::KeyboardMouse
            },
            width: 1280.0,
            height_px: 0,
            down: vec![],
            hits: vec![],
            held: [false; Action::COUNT],
            stale: [false; Action::COUNT],
            gameplay: false,
            mouse: Vec2::ZERO,
            pointer: None,
            pointer_down: false,
            pointer_hit: false,
            pointer_shown: false,
            axes: [0.0; 6],
            look_edge: 0.0,
            nav_held: false,
            nav: Repeater::default(),
            pad_crouch: false,
            thumbs: Thumbs::default(),
            pointing: None,
            second_pointer: None,
            zoom: 0.0,
            zoom_shown: 0.0,
            pads: vec![],
            links: vec![],
            pad_style: PadStyle::default(),
            pad_system: None,
            cursor: None,
        }
    }
}

impl InputState {
    pub fn new(sdl: Option<&sdl3::Sdl>) -> Self {
        // Without these SDL turns fingers into fake mouse events and the back button leaves the game.
        for (hint, value) in [
            ("SDL_TOUCH_MOUSE_EVENTS", "0"),
            ("SDL_MOUSE_TOUCH_EVENTS", "0"),
            ("SDL_ANDROID_TRAP_BACK_BUTTON", "1"),
        ] {
            sdl3::hint::set(hint, value);
        }
        Self {
            pad_system: sdl.and_then(|s| {
                s.gamepad()
                    .map_err(|e| eprintln!("gamepads disabled: {e}"))
                    .ok()
            }),
            cursor: sdl.map(|s| s.mouse()),
            ..Self::default()
        }
    }

    pub fn event(&mut self, e: &Sdl, window: (u32, u32)) {
        self.width = 720.0 * window.0 as f32 / window.1.max(1) as f32;
        self.height_px = window.1;
        let to_virtual = 720.0 / window.1.max(1) as f32 * self.density;
        match *e {
            Sdl::KeyDown {
                scancode: Some(k),
                repeat: false,
                ..
            } => self.press(Source::Key(k)),
            Sdl::KeyUp {
                scancode: Some(k), ..
            } => self.release(Source::Key(k)),
            Sdl::MouseMotion {
                x, y, xrel, yrel, ..
            } => self.mouse_moved(vec2(x, y) * to_virtual, vec2(xrel, yrel)),
            Sdl::MouseWheel { y, .. } if !self.gameplay => self.zoom += y * 0.18,
            Sdl::MouseButtonDown {
                mouse_btn, x, y, ..
            } => {
                self.press(Source::Mouse(mouse_btn));
                if mouse_btn == MouseButton::Left {
                    self.point(vec2(x, y) * to_virtual, true);
                }
            }
            Sdl::MouseButtonUp { mouse_btn, .. } => {
                self.release(Source::Mouse(mouse_btn));
                if mouse_btn == MouseButton::Left {
                    self.pointer_down = false;
                }
            }
            Sdl::GamepadAdded { which, .. } => self.connect(which),
            Sdl::GamepadRemoved { which, .. } => self.disconnect(which),
            Sdl::GamepadButtonDown { which, button, .. } => {
                self.pad_used(which);
                self.press(Source::Pad(button));
            }
            Sdl::GamepadButtonUp { button, .. } => self.release(Source::Pad(button)),
            Sdl::GamepadAxisMotion {
                which, axis, value, ..
            } => self.axis_moved(which, axis, value as f32 / 32767.0),
            Sdl::FingerDown {
                finger_id, x, y, ..
            } => self.finger_down(finger_id, vec2(x * self.width, y * 720.0)),
            Sdl::FingerMotion {
                finger_id, x, y, ..
            } => self.finger_moved(finger_id, vec2(x * self.width, y * 720.0)),
            Sdl::FingerUp { finger_id, .. } => self.finger_up(finger_id, false),
            Sdl::FingerCanceled { finger_id, .. } => self.finger_up(finger_id, true),
            Sdl::Window {
                win_event: WindowEvent::FocusLost,
                ..
            }
            | Sdl::AppWillEnterBackground { .. } => self.release_all(),
            _ => {}
        }
    }

    fn press(&mut self, s: Source) {
        // The back gesture of a phone arrives as a key.
        if s != Source::Key(Scancode::AcBack) {
            self.device = s.device();
        }
        if !self.down.contains(&s) {
            self.down.push(s);
            self.hits.push(s);
        }
    }
    fn release(&mut self, s: Source) {
        self.down.retain(|d| *d != s);
    }
    fn release_all(&mut self) {
        self.down.clear();
        self.pad_crouch = false;
        self.hits.clear();
        self.axes = [0.0; 6];
        self.pointer_down = false;
        self.pointer_hit = false;
        self.thumbs = Thumbs::default();
        self.pointing = None;
        self.second_pointer = None;
        self.zoom = 0.0;
    }

    fn mouse_moved(&mut self, pos: Vec2, rel: Vec2) {
        // Desk vibrations must not steal the prompts from a gamepad player.
        if self.device == Device::KeyboardMouse || rel.length() > 3.0 {
            self.device = Device::KeyboardMouse;
            self.mouse += rel;
            self.pointer = Some(pos);
        }
    }
    fn point(&mut self, pos: Vec2, pressed: bool) {
        self.pointer = Some(pos);
        self.pointer_down = pressed;
        self.pointer_hit |= pressed;
    }

    fn connect(&mut self, id: JoystickId) {
        if self.pads.iter().any(|(i, _)| *i == id) {
            return;
        }
        match self.pad_system.as_ref().map(|s| s.open(id)) {
            Some(Ok(pad)) => {
                self.pad_style = PadStyle::of(&pad);
                if Link::is_dualsense(&pad) {
                    self.links.push((id, Link::default()))
                }
                self.pads.push((id, pad));
            }
            Some(Err(e)) => eprintln!("gamepad ignored: {e}"),
            None => {}
        }
    }
    fn disconnect(&mut self, id: JoystickId) {
        self.pads.retain(|(i, _)| *i != id);
        self.links.retain(|(i, _)| *i != id);
        self.down.retain(|s| s.device() != Device::Gamepad);
        self.axes = [0.0; 6];
        if self.pads.is_empty() && self.device == Device::Gamepad {
            self.device = Self::default().device;
        }
    }
    fn pad_used(&mut self, id: JoystickId) {
        if let Some((_, pad)) = self.pads.iter().find(|(i, _)| *i == id) {
            self.pad_style = PadStyle::of(pad);
        }
    }
    fn axis_moved(&mut self, id: JoystickId, axis: Axis, value: f32) {
        self.axes[axis as usize] = value.clamp(-1.0, 1.0);
        if matches!(axis, Axis::TriggerLeft | Axis::TriggerRight) {
            let s = Source::Trigger(axis);
            if value > TRIGGER_ON && !self.down.contains(&s) {
                self.pad_used(id);
                self.press(s);
            } else if value < TRIGGER_ON * 0.7 {
                self.release(s);
            }
        } else if value.abs() > DEAD_ZONE * 1.8 {
            self.pad_used(id);
            self.device = Device::Gamepad;
        }
    }

    fn finger_down(&mut self, id: u64, pos: Vec2) {
        self.device = Device::Touch;
        if self.gameplay {
            let cue = self.thumbs.down(id, pos, self.width);
            self.act(cue);
        } else if self.pointing.is_some() {
            self.second_pointer = Some((id, pos));
        } else {
            self.pointing = Some(id);
            self.point(pos, true);
        }
    }
    fn finger_moved(&mut self, id: u64, pos: Vec2) {
        let span = |s: &Self| s.pointer.zip(s.second_pointer).map(|(a, (_, b))| a.distance(b).max(16.0));
        let before = span(self);
        if self.pointing == Some(id) {
            self.pointer = Some(pos);
        }
        if let Some((finger, at)) = &mut self.second_pointer && *finger == id { *at = pos; }
        if let Some((a, b)) = before.zip(span(self)) { self.zoom += (b / a).ln(); }
        let cue = self.thumbs.moved(id, pos);
        self.act(cue);
    }
    fn finger_up(&mut self, id: u64, cancelled: bool) {
        if self.second_pointer.is_some_and(|(f, _)| f == id) { self.second_pointer = None; }
        if self.pointing == Some(id) {
            self.pointing = None;
            self.second_pointer = None;
            self.pointer_down = false;
            if cancelled {
                self.pointer = None;
                self.pointer_hit = false;
            }
        }
        let cue = self.thumbs.up(id, cancelled);
        self.act(cue);
    }
    fn act(&mut self, cue: Option<Cue>) {
        match cue {
            Some(Cue::Press(a)) => self.press(Source::Touch(a)),
            Some(Cue::Release(a)) => self.release(Source::Touch(a)),
            // One held frame, like any tap that is shorter than that.
            Some(Cue::Pulse(a)) => self.hits.push(Source::Touch(a)),
            Some(Cue::Both(a, b)) => self.hits.extend([Source::Touch(a), Source::Touch(b)]),
            None => {}
        }
    }

    /// Once per frame. `gameplay` = false in menus: only `nav`, `confirm`, `back` and `pause` report then.
    ///
    /// `nav` pulses for a single frame per menu step, x right and y up.
    pub fn poll(&mut self, dt: f32, gameplay: bool) -> Input {
        if gameplay != self.gameplay {
            self.change_mode(gameplay);
        }
        let now = self.situation.filter(|_| gameplay);
        let cue = self.thumbs.update(dt, now.as_ref());
        self.act(cue);
        let mut btn = [Btn::default(); Action::COUNT];
        for a in Action::ALL {
            btn[a as usize] = self.button(a);
        }
        self.hits.clear();
        let at = |a: Action| btn[a as usize];
        let on = |a: Action| if at(a).held { 1.0 } else { 0.0 };
        let mut i = Input {
            pause: at(Action::Pause),
            // On a gamepad only a menu leaves that button free.
            map: if gameplay && self.device != Device::KeyboardMouse { Btn::default() } else { at(Action::Map) },
            device: self.device,
            ..Default::default()
        };
        if gameplay {
            let keys = vec2(
                on(Action::Right) - on(Action::Left),
                on(Action::Forward) - on(Action::Backward),
            );
            i.mv = (keys + self.pad_stick(Axis::LeftX, Axis::LeftY, 1.2) + self.thumb_stick())
                .clamp_length_max(1.0);
            i.look = self.look(dt, at(Action::Aim).held);
            (i.jump, i.interact, i.grapple, i.dodge) = (
                at(Action::Jump),
                at(Action::Interact),
                at(Action::Grapple),
                at(Action::Dodge),
            );
            (i.fire, i.aim, i.melee, i.kick, i.heal) = (
                at(Action::Fire),
                at(Action::Aim),
                at(Action::Melee),
                at(Action::Kick),
                at(Action::Heal),
            );
            (i.guard, i.slide, i.sprint) = (at(Action::Guard), at(Action::Slide), at(Action::Sprint));
            (i.walk, i.crouch, i.lamp) = (at(Action::Walk), at(Action::Crouch), at(Action::Lamp));
            // The D-pad and the left stick use the same thumb.
            self.pad_crouch = self.device == Device::Gamepad && (self.pad_crouch ^ i.crouch.pressed)
                && !(i.jump.pressed || i.slide.pressed || i.dodge.pressed || i.sprint.pressed || i.guard.pressed);
            if self.device == Device::Gamepad {
                i.crouch.held = self.pad_crouch;
            }
            (i.first, i.second, i.swap) = (
                at(Action::FirstWeapon),
                at(Action::SecondWeapon),
                at(Action::SwapWeapon),
            );
        } else {
            let keys = vec2(
                on(Action::NavRight) - on(Action::NavLeft),
                on(Action::NavUp) - on(Action::NavDown),
            );
            let dir = nav_direction(keys + self.pad_stick(Axis::LeftX, Axis::LeftY, 1.0));
            self.nav_held &= dir != Vec2::ZERO;
            i.nav = self.nav.step(if self.nav_held { Vec2::ZERO } else { dir }, dt);
            i.confirm = at(Action::Confirm);
            i.back = at(Action::Back);
            i.turn = self.pad_stick(Axis::RightX, Axis::RightY, 1.9).x * PAD_LOOK_SPEED.x * dt;
            i.page = at(Action::NextTab).pressed as i32 - at(Action::PrevTab).pressed as i32;
        }
        self.mouse = Vec2::ZERO;
        self.zoom_shown = std::mem::take(&mut self.zoom);
        // Consume the edge even while held, so releasing a drag ends it this frame.
        self.pointer_shown = std::mem::take(&mut self.pointer_hit) || self.pointer_down;
        if let Some(c) = &self.cursor {
            c.show_cursor(self.device == Device::KeyboardMouse);
        }
        i
    }

    fn change_mode(&mut self, gameplay: bool) {
        self.gameplay = gameplay;
        self.pad_crouch = false;
        self.nav_held = true;
        // Directions may stay held: nobody wants to press W again after closing a menu.
        self.stale = Action::ALL.map(|a| !a.is_direction());
        self.hits.clear();
        self.nav = Repeater {
            dir: Vec2::ZERO,
            wait: NAV_DELAY,
        };
        // Fingers that are still down mean nothing in the new screen.
        self.thumbs = Thumbs::default();
        self.pointing = None;
        self.second_pointer = None;
        self.zoom = 0.0;
        self.down.retain(|s| s.device() != Device::Touch);
        self.pointer_down = false;
        self.pointer_hit = false;
        if self.device == Device::Touch {
            self.pointer = None;
        }
    }

    fn button(&mut self, a: Action) -> Btn {
        let n = a as usize;
        let hit = self.bindings.sources(a).any(|s| self.hits.contains(&s));
        let mut now = hit || self.bindings.sources(a).any(|s| self.down.contains(&s));
        let thumbs = self.device == Device::Touch;
        match a {
            Action::Aim if thumbs => now = self.thumbs.aiming(),
            Action::Sprint if thumbs => now = self.thumbs.sprinting(),
            Action::Crouch if thumbs => now |= self.thumbs.crouching(),
            _ => {}
        }
        self.stale[n] &= now;
        now &= !self.stale[n];
        let before = std::mem::replace(&mut self.held[n], now);
        // Firing with a thumb also aims, but only the aim button itself asks for another target.
        let begins = !before && !(thumbs && a == Action::Aim);
        Btn {
            held: now,
            pressed: now && (hit || begins),
            released: before && !now,
        }
    }

    fn pad_stick(&self, x: Axis, y: Axis, exponent: f32) -> Vec2 {
        shape_stick(
            vec2(self.axes[x as usize], -self.axes[y as usize]),
            exponent,
        )
    }

    /// Movement of the left thumb, x right and y forward.
    fn thumb_stick(&self) -> Vec2 {
        shape_stick(self.thumbs.push() * vec2(1.0, -1.0), 1.0)
    }
    /// Fast swipes turn further than slow ones, so half a screen can cover a full turn.
    fn thumb_look(&mut self, dt: f32) -> Vec2 {
        let drag = self.thumbs.take_drag();
        let speed = drag.length() / dt.max(1e-3);
        let gain = 1.0 + ((speed - 350.0) / 1600.0).clamp(0.0, 1.0) * 1.3;
        vec2(drag.x, -drag.y) * TOUCH_LOOK_SPEED * gain
    }

    fn look(&mut self, dt: f32, aiming: bool) -> Vec2 {
        let stick = self.pad_stick(Axis::RightX, Axis::RightY, 1.9);
        let at_edge = stick.length() > 0.97 && !aiming;
        self.look_edge = if at_edge {
            (self.look_edge + dt / 0.45).min(1.0)
        } else {
            0.0
        };
        let speed = if aiming {
            PAD_AIM_SLOWDOWN
        } else {
            1.0 + PAD_LOOK_BOOST * self.look_edge
        };
        let pad = stick * PAD_LOOK_SPEED * speed * dt;
        let mouse = vec2(self.mouse.x, -self.mouse.y) * MOUSE_SPEED;
        pad + mouse + self.thumb_look(dt)
    }

    /// `strength` 0..1. Does nothing without a gamepad that can shake.
    pub fn rumble(&mut self, strength: f32, seconds: f32) {
        if self.device != Device::Gamepad {
            return;
        }
        let force = (strength.clamp(0.0, 1.0) * 65535.0) as u16;
        let ms = (seconds.clamp(0.0, 5.0) * 1000.0) as u32;
        for (_, pad) in &mut self.pads {
            // Many gamepads have no motors; that is not an error worth reporting.
            let _ = pad.set_rumble(force, force / 2, ms);
        }
    }
    /// What a DualSense makes the hands feel; `None` lets go of it. See `crate::dualsense`.
    pub fn feel(&mut self, feel: Option<Feel>, speaker: bool) {
        for (id, link) in &mut self.links {
            if let Some((_, pad)) = self.pads.iter_mut().find(|(i, _)| i == id) {
                link.show(pad, feel, speaker)
            }
        }
    }
    /// One of them is on a cable, where it also takes sound.
    pub fn wired_dualsense(&self) -> bool {
        let wired = |id: &JoystickId| self.pads.iter().any(|(i, p)| i == id && matches!(p.connection_state(), Ok(ConnectionState::Wired)));
        self.links.iter().any(|(id, _)| wired(id))
    }
    pub fn plays_with_pad(&self) -> bool {
        self.device == Device::Gamepad
    }
    /// Before the game ends: a trigger must not stay stiff on the desktop.
    pub fn let_go(&mut self) {
        if self.links.iter().any(|(_, l)| l.touched()) {
            self.feel(None, false);
            // SDL sends from another thread and forgets what is still waiting when it closes.
            std::thread::sleep(std::time::Duration::from_millis(40));
        }
    }
    pub fn wants_mouse_capture(&self) -> bool {
        self.device != Device::Touch
    }
    /// For drawing the touch controls and pointing at menus.
    pub fn touch(&self) -> TouchView {
        TouchView {
            active: self.device == Device::Touch,
            stick: self.thumbs.stick(),
            layout: self.thumbs.layout(),
            buttons: self.thumbs.buttons(),
            near: self.thumbs.near(),
            pointer: self
                .pointer
                .filter(|_| !self.gameplay && self.device != Device::Gamepad)
                .map(|p| (p, self.pointer_shown)),
            zoom: self.zoom_shown,
            pinching: self.second_pointer.is_some(),
            pad: self.pad_style,
            height_px: self.height_px,
        }
    }
}

/// Dominant axis as a unit step, or zero.
fn nav_direction(v: Vec2) -> Vec2 {
    if v.length() < NAV_THRESHOLD {
        Vec2::ZERO
    } else if v.x.abs() > v.y.abs() {
        vec2(v.x.signum(), 0.0)
    } else {
        vec2(0.0, v.y.signum())
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::ui::touch::tests::{ALL, CALM};

    const WINDOW: (u32, u32) = (1600, 720);
    const DT: f32 = 1.0 / 60.0;

    fn key(k: Scancode, down: bool) -> Sdl {
        let (timestamp, window_id, keymod) = (0, 0, sdl3::keyboard::Mod::empty());
        let (keycode, scancode, repeat, which, raw) = (None, Some(k), false, 0, 0);
        if down {
            Sdl::KeyDown {
                timestamp,
                window_id,
                keycode,
                scancode,
                keymod,
                repeat,
                which,
                raw,
            }
        } else {
            Sdl::KeyUp {
                timestamp,
                window_id,
                keycode,
                scancode,
                keymod,
                repeat,
                which,
                raw,
            }
        }
    }
    /// `pos` in virtual pixels.
    pub fn finger(id: u64, pos: Vec2, down: bool) -> Sdl {
        let (x, y) = (pos.x / 1600.0, pos.y / 720.0);
        if down {
            Sdl::FingerDown {
                timestamp: 0,
                touch_id: 1,
                finger_id: id,
                x,
                y,
                dx: 0.0,
                dy: 0.0,
                pressure: 1.0,
                window_id: 0,
            }
        } else {
            Sdl::FingerUp {
                timestamp: 0,
                touch_id: 1,
                finger_id: id,
                x,
                y,
                dx: 0.0,
                dy: 0.0,
                pressure: 0.0,
                window_id: 0,
            }
        }
    }
    pub fn slide(id: u64, pos: Vec2) -> Sdl {
        let (x, y) = (pos.x / 1600.0, pos.y / 720.0);
        Sdl::FingerMotion {
            timestamp: 0,
            touch_id: 1,
            finger_id: id,
            x,
            y,
            dx: 0.0,
            dy: 0.0,
            pressure: 1.0,
            window_id: 0,
        }
    }
    fn axis(axis: Axis, value: f32) -> Sdl {
        let value = (value * 32767.0) as i16;
        Sdl::GamepadAxisMotion {
            timestamp: 0,
            which: JoystickId::new(1),
            axis,
            value,
        }
    }
    fn pad(button: Button) -> Sdl {
        Sdl::GamepadButtonDown {
            timestamp: 0,
            which: JoystickId::new(1),
            button,
        }
    }
    fn feed(s: &mut InputState, events: impl IntoIterator<Item = Sdl>) {
        events.into_iter().for_each(|e| s.event(&e, WINDOW));
    }
    fn during(situation: Situation) -> InputState {
        let mut s = InputState::default();
        s.situation = Some(situation);
        (0..30).for_each(|_| drop(s.poll(DT, true)));
        s
    }
    /// With all the buttons of the full layout.
    fn playing() -> InputState {
        during(Situation { layout: ALL, ..CALM })
    }
    fn button_at(a: Action) -> Vec2 {
        let b = touch::FULL
            .iter()
            .find(|b| b.action == a)
            .expect("touch button");
        touch::center(b, 1600.0)
    }

    #[test]
    fn keys_press_hold_and_release() {
        let mut s = playing();
        feed(&mut s, [key(Scancode::Space, true), key(Scancode::W, true)]);
        let i = s.poll(DT, true);
        assert!(i.jump.pressed && i.jump.held && i.mv == vec2(0.0, 1.0));
        let i = s.poll(DT, true);
        assert!(!i.jump.pressed && i.jump.held);
        feed(&mut s, [key(Scancode::Space, false)]);
        let i = s.poll(DT, true);
        assert!(i.jump.released && !i.jump.held);
    }

    #[test]
    fn a_tap_within_one_frame_is_not_lost() {
        let mut s = playing();
        feed(&mut s, [key(Scancode::E, true), key(Scancode::E, false)]);
        let i = s.poll(DT, true);
        assert!(i.interact.pressed && i.interact.held);
        let i = s.poll(DT, true);
        assert!(i.interact.released && !i.interact.held);
    }

    #[test]
    fn diagonals_are_not_faster() {
        let mut s = playing();
        feed(&mut s, [key(Scancode::W, true), key(Scancode::D, true)]);
        assert!((s.poll(DT, true).mv.length() - 1.0).abs() < 1e-4);
    }

    #[test]
    fn the_button_that_closes_a_menu_does_not_act_in_the_game() {
        let mut s = InputState::default();
        s.poll(DT, false);
        feed(&mut s, [key(Scancode::Space, true), key(Scancode::W, true)]);
        assert!(s.poll(DT, false).confirm.pressed);
        let i = s.poll(DT, true);
        assert!(
            !i.jump.held && !i.jump.pressed,
            "jump must wait for a new press"
        );
        assert_eq!(i.mv, vec2(0.0, 1.0), "movement continues at once");
        feed(&mut s, [key(Scancode::Space, false)]);
        s.poll(DT, true);
        feed(&mut s, [key(Scancode::Space, true)]);
        assert!(s.poll(DT, true).jump.pressed);
    }

    #[test]
    fn menus_do_not_leak_gameplay_and_repeat_navigation() {
        let mut s = InputState::default();
        s.poll(DT, false);
        feed(&mut s, [key(Scancode::S, true)]);
        let first = s.poll(DT, false);
        assert_eq!((first.nav, first.mv), (vec2(0.0, -1.0), Vec2::ZERO));
        let steps = (0..60)
            .filter(|_| s.poll(DT, false).nav != Vec2::ZERO)
            .count();
        assert!((4..=8).contains(&steps), "{steps} repeats in a second");
    }

    #[test]
    fn escape_and_android_back_pause() {
        for k in [Scancode::Escape, Scancode::AcBack] {
            let mut s = playing();
            feed(&mut s, [key(k, true)]);
            assert!(s.poll(DT, true).pause.pressed);
            assert!(
                !s.poll(DT, false).back.pressed,
                "{k:?} must not also leave the pause menu"
            );
            feed(&mut s, [key(k, false)]);
            s.poll(DT, false);
            feed(&mut s, [key(k, true)]);
            assert!(s.poll(DT, false).back.pressed);
        }
    }

    /// Pausing with the back gesture is still playing by touch.
    #[test]
    fn android_back_is_no_keyboard() {
        let mut s = playing();
        feed(&mut s, [finger(1, vec2(900.0, 300.0), true)]);
        s.poll(DT, true);
        feed(&mut s, [key(Scancode::AcBack, true)]);
        let i = s.poll(DT, true);
        assert!(i.pause.pressed && i.device == Device::Touch && s.touch().active);
        feed(&mut s, [key(Scancode::Escape, true)]);
        assert_eq!(s.poll(DT, true).device, Device::KeyboardMouse);
    }

    #[test]
    fn sticks_have_dead_zone_and_reach_full_speed() {
        assert_eq!(shape_stick(vec2(0.1, 0.1), 1.0), Vec2::ZERO);
        assert!((shape_stick(vec2(0.0, 0.96), 1.7).y - 1.0).abs() < 1e-4);
        let (soft, hard) = (
            shape_stick(vec2(0.5, 0.0), 1.9).x,
            shape_stick(vec2(0.5, 0.0), 1.0).x,
        );
        assert!(soft < hard && soft > 0.0);
        let mut s = playing();
        feed(&mut s, [axis(Axis::LeftY, -1.0), axis(Axis::RightX, 1.0)]);
        let i = s.poll(DT, true);
        assert!(i.mv.y > 0.99 && i.look.x > 0.0 && i.device == Device::Gamepad);
    }

    #[test]
    fn triggers_act_as_buttons_with_hysteresis() {
        let mut s = playing();
        feed(&mut s, [axis(Axis::TriggerRight, 0.5)]);
        assert!(s.poll(DT, true).fire.pressed);
        feed(&mut s, [axis(Axis::TriggerRight, 0.3)]);
        assert!(s.poll(DT, true).fire.held);
        feed(&mut s, [axis(Axis::TriggerRight, 0.1)]);
        assert!(s.poll(DT, true).fire.released);
    }

    #[test]
    fn the_device_follows_the_last_control_used() {
        let mut s = playing();
        feed(&mut s, [pad(Button::South)]);
        assert_eq!(s.poll(DT, true).device, Device::Gamepad);
        let nudge = |xrel| Sdl::MouseMotion {
            timestamp: 0,
            window_id: 0,
            which: 0,
            mousestate: sdl3::mouse::MouseState::from_sdl_state(0),
            x: 5.0,
            y: 5.0,
            xrel,
            yrel: 0.0,
        };
        feed(&mut s, [nudge(1.0)]);
        assert_eq!(
            s.poll(DT, true).device,
            Device::Gamepad,
            "vibration is ignored"
        );
        feed(&mut s, [nudge(20.0)]);
        assert_eq!(s.poll(DT, true).device, Device::KeyboardMouse);
        feed(&mut s, [finger(1, vec2(100.0, 500.0), true)]);
        assert_eq!(s.poll(DT, true).device, Device::Touch);
        assert!(!s.wants_mouse_capture());
    }

    #[test]
    fn a_stick_still_pushed_from_playing_does_not_choose_in_a_menu() {
        let mut s = InputState::new(None);
        feed(&mut s, [axis(Axis::LeftX, 1.0)]);
        assert!(s.poll(DT, true).mv.x > 0.9);
        for _ in 0..120 {
            assert_eq!(s.poll(DT, false).nav, Vec2::ZERO);
        }
        feed(&mut s, [axis(Axis::LeftX, 0.0)]);
        s.poll(DT, false);
        feed(&mut s, [axis(Axis::LeftX, 1.0), axis(Axis::RightX, 1.0)]);
        let i = s.poll(DT, false);
        assert!(i.nav == Vec2::X && i.turn > 0.0 && i.look == Vec2::ZERO);
    }

    #[test]
    fn fingers_move_look_and_press_at_the_same_time() {
        let mut s = playing();
        let (stick, look) = (vec2(250.0, 500.0), vec2(900.0, 300.0));
        feed(
            &mut s,
            [
                finger(1, stick, true),
                finger(2, look, true),
                finger(3, button_at(Action::Jump), true),
            ],
        );
        assert!(s.poll(DT, true).jump.pressed);
        feed(
            &mut s,
            [
                slide(1, stick - vec2(0.0, 78.0)),
                slide(2, look + vec2(20.0, 0.0)),
            ],
        );
        let i = s.poll(DT, true);
        assert!(i.mv.y > 0.99 && i.mv.x.abs() < 1e-3, "{:?}", i.mv);
        assert!(i.look.x > 0.05 && i.look.y == 0.0 && i.jump.held);
        // Lifting one finger leaves the others alone.
        feed(&mut s, [finger(2, look, false)]);
        let i = s.poll(DT, true);
        assert!(i.look == Vec2::ZERO && i.mv.y > 0.99 && i.jump.held);
        feed(
            &mut s,
            [finger(3, Vec2::ZERO, false), finger(1, Vec2::ZERO, false)],
        );
        let i = s.poll(DT, true);
        assert!(i.jump.released && i.mv == Vec2::ZERO);
    }

    #[test]
    fn a_long_push_sprints_once_and_releases_without_lifting_the_thumb() {
        for mut s in [playing(), during(CALM)] {
            let base = vec2(245.0, 510.0);
            feed(&mut s, [finger(1, base, true), slide(1, base - Vec2::Y * 78.0)]);
            let jog = s.poll(DT, true);
            assert!(jog.mv.y > 0.99 && !jog.sprint.held);
            for d in [92.0, 104.0, 116.0] {
                feed(&mut s, [slide(1, base - Vec2::Y * d)]);
            }
            assert!(s.poll(DT, true).sprint.pressed);
            let held = s.poll(DT, true);
            assert!(held.sprint.held && !held.sprint.pressed);
            feed(&mut s, [slide(1, base - Vec2::Y * 88.0)]);
            let release = s.poll(DT, true);
            assert!(release.sprint.released && release.mv.y > 0.4);
            feed(&mut s, [slide(1, base - Vec2::Y * 164.0)]);
            assert!(s.poll(DT, true).sprint.pressed);
            feed(&mut s, [finger(1, base, false)]);
            assert!(s.poll(DT, true).sprint.released);
        }
    }

    #[test]
    fn close_combat_controls_do_not_steal_interact_or_dodge() {
        use Scancode::*;
        let mut s = playing();
        feed(&mut s, [key(W, true), key(LShift, true), key(C, true)]);
        let i = s.poll(DT, true);
        assert!(i.mv == Vec2::Y && i.sprint.pressed && i.slide.pressed && !i.dodge.pressed && !i.crouch.held);
        feed(&mut s, [key(Q, true), key(F, true)]);
        let i = s.poll(DT, true);
        assert!(i.guard.pressed && i.melee.pressed && !i.interact.pressed && i.sprint.held && !i.sprint.pressed);
        feed(&mut s, [key(E, true), key(LCtrl, true)]);
        let i = s.poll(DT, true);
        assert!(i.dodge.pressed && i.interact.pressed && !i.guard.pressed && !i.melee.pressed);
        feed(&mut s, [key(G, true)]);
        let i = s.poll(DT, true);
        assert!(i.kick.pressed && !i.melee.pressed && !i.grapple.pressed);

        let mut pad_input = playing();
        feed(&mut pad_input, [pad(Button::DPadDown)]);
        assert!(pad_input.poll(DT, true).crouch.held);
        feed(&mut pad_input, [pad(Button::LeftStick), pad(Button::RightStick)]);
        let i = pad_input.poll(DT, true);
        assert!(i.sprint.pressed && i.slide.pressed && !i.crouch.held);
        // Which of punching and using it is depends on what is in front of her, see `Game::sort_hands`.
        feed(&mut pad_input, [pad(Button::LeftShoulder), pad(Button::West)]);
        let i = pad_input.poll(DT, true);
        assert!(i.guard.pressed && i.melee.pressed && i.interact.pressed && !i.kick.pressed && !i.dodge.pressed);
        feed(&mut pad_input, [pad(Button::North), pad(Button::RightShoulder)]);
        let i = pad_input.poll(DT, true);
        assert!(i.kick.pressed && i.grapple.pressed && !i.melee.pressed);
    }

    #[test]
    fn atlas_keyboard_and_dpad_confirm_only_once_and_do_not_jump_on_arrival() {
        use crate::{chapter::Chapter, ui::{Run, Ui, UiAction}};
        for gamepad in [false, true] {
            let mut s = InputState::new(None);
            let mut u = Ui::default();
            u.update(DT, &Input::default(), &mut vec![]);
            u.return_to_map(Run::default(), true);
            let mut press = |k, b, release: bool| {
                feed(&mut s, [if gamepad { pad(b) } else { key(k, true) }]);
                let actions = u.update(DT, &s.poll(DT, false), &mut vec![]);
                if release {
                    let up = Sdl::GamepadButtonUp { timestamp: 0, which: JoystickId::new(1), button: b };
                    feed(&mut s, [if gamepad { up } else { key(k, false) }]);
                    assert!(u.update(DT, &s.poll(DT, false), &mut vec![]).is_empty());
                }
                actions
            };
            assert!(press(Scancode::Tab, Button::RightShoulder, true).is_empty());
            assert!(press(Scancode::Down, Button::DPadDown, true).is_empty());
            assert!(press(Scancode::Return, Button::South, true).is_empty());
            assert!(press(Scancode::Escape, Button::East, true).is_empty());
            assert!(press(Scancode::Return, Button::South, true).is_empty());
            assert_eq!(press(Scancode::Return, Button::South, false),
                [UiAction::Play { chapter: Chapter::Court, fresh: true }]);
            assert!(u.update(DT, &s.poll(DT, false), &mut vec![]).is_empty());
            let i = s.poll(DT, true);
            assert!(!i.jump.pressed && !i.fire.pressed && !i.interact.pressed);
        }
    }

    #[test]
    fn the_stick_follows_a_drifting_thumb() {
        let mut s = playing();
        let start = vec2(250.0, 500.0);
        feed(
            &mut s,
            [finger(1, start, true), slide(1, start + vec2(300.0, 0.0))],
        );
        assert!(s.poll(DT, true).mv.x > 0.99);
        feed(
            &mut s,
            [slide(
                1,
                start + vec2(300.0 - 2.0 * touch::STICK_RADIUS, 0.0),
            )],
        );
        assert!(
            s.poll(DT, true).mv.x < -0.99,
            "turning back responds at once"
        );
    }

    #[test]
    fn touch_aim_toggles_and_firing_implies_aiming() {
        let mut s = playing();
        let aim = button_at(Action::Aim);
        feed(&mut s, [finger(1, aim, true), finger(1, aim, false)]);
        assert!(s.poll(DT, true).aim.pressed);
        assert!(s.poll(DT, true).aim.held, "stays on without the finger");
        feed(&mut s, [finger(1, aim, true), finger(1, aim, false)]);
        assert!(s.poll(DT, true).aim.released);
        feed(&mut s, [finger(2, button_at(Action::Fire), true)]);
        let i = s.poll(DT, true);
        assert!(i.fire.pressed && i.aim.held);
        feed(
            &mut s,
            [slide(2, button_at(Action::Fire) - vec2(30.0, 0.0))],
        );
        assert!(
            s.poll(DT, true).look.x < 0.0,
            "the firing thumb also turns the camera"
        );
    }

    fn minimal_at(slot: usize) -> Vec2 {
        touch::center(&touch::MINIMAL[slot], 1600.0)
    }
    fn tap(s: &mut InputState, slot: usize) {
        let at = minimal_at(slot);
        feed(s, [finger(9, at, true), finger(9, at, false)]);
    }

    #[test]
    fn taps_shorter_than_a_frame_count() {
        let fight = Situation {
            fight: true,
            grapple: true,
            hp: 0.4,
            ..CALM
        };
        let mut s = during(fight);
        for (slot, button) in [
            (touch::JUMP, (|i| i.jump) as fn(&Input) -> Btn),
            (touch::DODGE, |i| i.dodge),
            (touch::ATTACK, |i| i.fire),
            (touch::CONTEXT, |i| i.grapple),
            (touch::HEAL, |i| i.heal),
            (touch::PAUSE, |i| i.pause),
        ] {
            tap(&mut s, slot);
            assert!(button(&s.poll(DT, true)).pressed, "{slot}");
            assert!(button(&s.poll(DT, true)).released, "{slot}");
        }
    }

    #[test]
    fn the_attack_button_kicks_aims_and_unleashes() {
        let close = Situation {
            fight: true,
            near: true,
            burst: true,
            ..CALM
        };
        let mut s = during(close);
        for _ in 0..3 {
            tap(&mut s, touch::ATTACK);
            let i = s.poll(DT, true);
            assert!(i.melee.pressed && !i.fire.held && !i.aim.held);
            assert!(!s.poll(DT, true).melee.held);
        }
        tap(&mut s, touch::CONTEXT);
        let i = s.poll(DT, true);
        assert!(
            i.melee.pressed && i.aim.held,
            "the burst needs both at once"
        );

        let mut s = during(Situation {
            near: false,
            ..close
        });
        tap(&mut s, touch::ATTACK);
        let i = s.poll(DT, true);
        assert!(i.fire.pressed && i.aim.held && !i.aim.pressed);
        assert!((0..50).all(|_| s.poll(DT, true).aim.held));
        (0..10).for_each(|_| drop(s.poll(DT, true)));
        assert!(!s.poll(DT, true).aim.held);
    }

    #[test]
    fn hiding_holds_the_crouch() {
        let mut s = during(Situation { hide: true, ..CALM });
        tap(&mut s, touch::CONTEXT);
        assert!(s.poll(DT, true).crouch.pressed);
        assert!((0..60).all(|_| s.poll(DT, true).crouch.held));
        s.poll(DT, false);
        assert!(!s.poll(DT, true).crouch.held, "the pause ends it");
    }

    /// Whatever the touch buttons do, the other devices never notice.
    #[test]
    fn other_devices_ignore_the_touch_layout() {
        let play = |situation: Option<Situation>| {
            let mut s = InputState::default();
            s.situation = situation;
            let mut seen = vec![];
            let mut run = |s: &mut InputState, events: Vec<Sdl>| {
                feed(s, events);
                (0..3).for_each(|_| seen.push(format!("{:?}", s.poll(DT, true))));
            };
            for k in [
                Scancode::W,
                Scancode::Space,
                Scancode::C,
                Scancode::F,
                Scancode::E,
                Scancode::Q,
            ] {
                run(&mut s, vec![key(k, true)]);
                run(&mut s, vec![key(k, false)]);
            }
            run(
                &mut s,
                vec![axis(Axis::LeftY, -1.0), axis(Axis::RightX, 0.7)],
            );
            run(
                &mut s,
                vec![axis(Axis::TriggerLeft, 1.0), axis(Axis::TriggerRight, 1.0)],
            );
            run(
                &mut s,
                vec![pad(Button::South), pad(Button::East), pad(Button::West)],
            );
            seen
        };
        let plain = play(None);
        let busy = Situation {
            fight: true,
            near: true,
            hide: true,
            grapple: true,
            hp: 0.2,
            ..CALM
        };
        for s in [CALM, busy, Situation { layout: ALL, ..busy }] {
            assert_eq!(play(Some(s)), plain);
        }
    }

    #[test]
    fn fingers_point_in_menus_and_never_carry_over() {
        let mut s = playing();
        feed(&mut s, [finger(1, button_at(Action::Pause), true)]);
        assert!(s.poll(DT, true).pause.pressed);
        s.poll(DT, false);
        feed(&mut s, [finger(1, vec2(700.0, 300.0), false)]);
        s.poll(DT, false);
        assert_eq!(
            s.touch().pointer,
            None,
            "the finger that paused does not click"
        );
        feed(
            &mut s,
            [
                finger(2, vec2(700.0, 300.0), true),
                finger(2, vec2(700.0, 300.0), false),
            ],
        );
        s.poll(DT, false);
        let near = |p: Option<(Vec2, bool)>, down| {
            p.is_some_and(|(p, d)| p.distance(vec2(700.0, 300.0)) < 0.1 && d == down)
        };
        assert!(
            near(s.touch().pointer, true),
            "even the shortest tap shows as a press"
        );
        s.poll(DT, false);
        assert!(near(s.touch().pointer, false));
    }

    #[test]
    fn losing_focus_releases_everything() {
        let mut s = playing();
        feed(
            &mut s,
            [key(Scancode::W, true), finger(1, vec2(1000.0, 200.0), true)],
        );
        s.poll(DT, true);
        feed(
            &mut s,
            [Sdl::Window {
                timestamp: 0,
                window_id: 0,
                win_event: WindowEvent::FocusLost,
            }],
        );
        assert_eq!(s.poll(DT, true).mv, Vec2::ZERO);

        let mut s = during(Situation {
            hide: true,
            fight: true,
            ..CALM
        });
        tap(&mut s, touch::ATTACK);
        tap(&mut s, touch::CONTEXT);
        let walk = vec2(200.0, 500.0);
        feed(
            &mut s,
            [finger(1, walk, true), slide(1, walk + vec2(60.0, 0.0))],
        );
        let i = s.poll(DT, true);
        assert!(i.mv.x > 0.0 && i.aim.held && i.crouch.held);
        feed(
            &mut s,
            [Sdl::Window {
                timestamp: 0,
                window_id: 0,
                win_event: WindowEvent::FocusLost,
            }],
        );
        let i = s.poll(DT, true);
        assert!(i.mv == Vec2::ZERO && !i.aim.held && !i.crouch.held);
        assert!(s.touch().stick.is_none());
    }

    #[test]
    fn rebinding_moves_a_key_between_actions() {
        let mut b = Bindings::default();
        b.rebind(Action::Jump, Source::Key(Scancode::F));
        assert_eq!(
            b.first(Action::Jump, Device::KeyboardMouse),
            Some(Source::Key(Scancode::F))
        );
        assert_eq!(b.first(Action::Melee, Device::KeyboardMouse), Some(Source::Mouse(MouseButton::X1)));
        assert_eq!(
            b.first(Action::Jump, Device::Gamepad),
            Some(Source::Pad(Button::South))
        );
        assert!(
            b.sources(Action::Confirm)
                .any(|s| s == Source::Key(Scancode::Space)),
            "menus keep their keys"
        );
    }

    #[test]
    fn the_map_has_a_key_everywhere_and_a_pad_button_in_menus() {
        let mut s = InputState::new(None);
        s.poll(DT, true);
        feed(&mut s, [key(Scancode::M, true)]);
        assert!(s.poll(DT, true).map.pressed);
        // Still held when the map has opened, so it does not close at once.
        assert!(!s.poll(DT, false).map.pressed);
        feed(&mut s, [key(Scancode::M, false)]);
        s.poll(DT, false);
        feed(&mut s, [key(Scancode::M, true)]);
        assert!(s.poll(DT, false).map.pressed);

        let mut s = InputState::new(None);
        s.poll(DT, true);
        feed(&mut s, [pad(Button::Back)]);
        let i = s.poll(DT, true);
        assert!(i.lamp.pressed && !i.map.pressed);
        let mut s = InputState::new(None);
        feed(&mut s, [pad(Button::Back)]);
        assert!(s.poll(DT, false).map.pressed);
    }

    #[test]
    fn every_action_has_a_control_on_every_device() {
        let b = Bindings::default();
        for a in Action::ALL.into_iter().filter(|a| !a.is_direction()) {
            // The swap is for thumbs; numbers and the pad pick the weapon itself.
            assert!(
                a == Action::SwapWeapon || b.first(a, Device::KeyboardMouse).is_some(),
                "{a:?} on keyboard"
            );
            assert!(matches!(a, Action::SwapWeapon | Action::Walk) || b.first(a, Device::Gamepad).is_some(), "{a:?} on gamepad");
            // Touch players walk by pushing the stick gently, and one button swaps the weapons.
            let other = matches!(a, Action::Walk | Action::Sprint | Action::FirstWeapon | Action::SecondWeapon);
            if (a.is_gameplay() && !other) || a == Action::Pause {
                assert!(b.first(a, Device::Touch).is_some(), "{a:?} on touch");
            }
        }
    }

    /// Talks to the real SDL through a virtual gamepad. Ignored by default because SDL belongs to the
    /// first thread that starts it: `cargo test --lib plugged -- --ignored`.
    #[test]
    #[ignore = "starts SDL"]
    fn gamepads_can_be_plugged_and_unplugged() {
        use sdl3::sys::joystick::*;
        use std::sync::atomic::{AtomicU32, Ordering};
        static RUMBLE: AtomicU32 = AtomicU32::new(0);
        unsafe extern "C" fn rumble(_: *mut std::ffi::c_void, low: u16, _: u16) -> bool {
            RUMBLE.store(low as u32, Ordering::Relaxed);
            true
        }
        sdl3::hint::set("SDL_JOYSTICK_ALLOW_BACKGROUND_EVENTS", "1");
        let sdl = sdl3::init().expect("SDL");
        let mut s = InputState::new(Some(&sdl));
        let mut pump = sdl.event_pump().expect("events");
        let mut run = |s: &mut InputState| {
            pump.pump_events();
            pump.poll_iter().for_each(|e| s.event(&e, WINDOW));
            s.poll(DT, true)
        };
        run(&mut s);
        assert_eq!(s.pads.len(), 0);

        let desc = SDL_VirtualJoystickDesc {
            version: size_of::<SDL_VirtualJoystickDesc>() as u32,
            r#type: SDL_JoystickType::GAMEPAD.0 as u16,
            naxes: 6,
            nbuttons: 15,
            button_mask: (1 << 15) - 1,
            axis_mask: (1 << 6) - 1,
            Rumble: Some(rumble),
            ..Default::default()
        };
        let id = unsafe { SDL_AttachVirtualJoystick(&desc) };
        run(&mut s);
        assert_eq!(s.pads.len(), 1, "opened when plugged in");
        let stick = unsafe { SDL_GetJoystickFromID(id) };
        unsafe {
            SDL_SetJoystickVirtualButton(stick, Button::South as i32, true);
            SDL_SetJoystickVirtualAxis(stick, Axis::LeftY as i32, -32768);
            SDL_SetJoystickVirtualAxis(stick, Axis::TriggerRight as i32, 32767);
        }
        // The first report of an axis arrives one update later.
        let first = run(&mut s);
        let i = run(&mut s);
        assert!(first.jump.pressed || i.jump.pressed);
        assert!(i.jump.held && i.mv.y > 0.99 && i.fire.held, "{i:?}");
        assert_eq!(i.device, Device::Gamepad);
        s.rumble(0.5, 0.2);
        assert!((32000..33000).contains(&RUMBLE.load(Ordering::Relaxed)));

        unsafe { SDL_DetachVirtualJoystick(id) };
        let i = run(&mut s);
        assert!(s.pads.is_empty() && !i.jump.held && i.mv == Vec2::ZERO);
        assert_ne!(i.device, Device::Gamepad);
    }

    /// The same with one that says it is a DualSense: `cargo test --lib a_dualsense -- --ignored`.
    #[test]
    #[ignore = "starts SDL"]
    fn a_dualsense_feels_the_weapon_and_is_left_as_it_was() {
        use sdl3::sys::joystick::*;
        use std::sync::Mutex;
        static SENT: Mutex<Vec<Vec<u8>>> = Mutex::new(vec![]);
        static LIGHT: Mutex<[u8; 3]> = Mutex::new([9; 3]);
        unsafe extern "C" fn effect(_: *mut std::ffi::c_void, data: *const std::ffi::c_void, size: i32) -> bool {
            SENT.lock().unwrap().push(unsafe { std::slice::from_raw_parts(data.cast::<u8>(), size as usize) }.to_vec());
            true
        }
        unsafe extern "C" fn led(_: *mut std::ffi::c_void, r: u8, g: u8, b: u8) -> bool {
            *LIGHT.lock().unwrap() = [r, g, b];
            true
        }
        let sent = || std::mem::take(&mut *SENT.lock().unwrap());
        sdl3::hint::set("SDL_JOYSTICK_ALLOW_BACKGROUND_EVENTS", "1");
        let sdl = sdl3::init().expect("SDL");
        let mut s = InputState::new(Some(&sdl));
        let mut pump = sdl.event_pump().expect("events");
        let desc = SDL_VirtualJoystickDesc {
            version: size_of::<SDL_VirtualJoystickDesc>() as u32,
            r#type: SDL_JoystickType::GAMEPAD.0 as u16,
            vendor_id: 0x054c,
            product_id: 0x0ce6,
            naxes: 6,
            nbuttons: 15,
            button_mask: (1 << 15) - 1,
            axis_mask: (1 << 6) - 1,
            SendEffect: Some(effect),
            SetLED: Some(led),
            ..Default::default()
        };
        let id = unsafe { SDL_AttachVirtualJoystick(&desc) };
        pump.pump_events();
        pump.poll_iter().for_each(|e| s.event(&e, WINDOW));
        assert_eq!((s.pads.len(), s.links.len(), s.pad_style), (1, 1, PadStyle::PlayStation));

        s.feel(None, false);
        s.let_go();
        assert!(sent().is_empty(), "switched off it hears nothing");
        let feel = Feel { weapon: Weapon::Pistols, ready: true, jammed: false, hp: 1.0 };
        (0..30).for_each(|_| s.feel(Some(feel), false));
        let pistols = sent();
        assert!(pistols.len() == 1 && pistols[0].len() == 47 && pistols[0][10] == 0x25, "once, not every frame: {pistols:?}");
        let healthy = *LIGHT.lock().unwrap();
        s.feel(Some(Feel { weapon: Weapon::Blunderbuss, hp: 0.2, ..feel }), true);
        let long = sent();
        assert!(long.len() == 1 && long[0][13] > pistols[0][13] && long[0][7] == 0x20);
        assert_ne!(*LIGHT.lock().unwrap(), healthy);
        s.let_go();
        let last = sent();
        assert_eq!((last.len(), last[0][10], last[0][21], last[0][7]), (1, 5, 5, 0), "loose again, and sound back where it was");
        unsafe { SDL_DetachVirtualJoystick(id) };
        pump.pump_events();
        pump.poll_iter().for_each(|e| s.event(&e, WINDOW));
        assert!(s.links.is_empty() && !s.wired_dualsense());
    }
}
