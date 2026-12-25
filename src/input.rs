//! Keyboard, mouse, gamepad and touch -> `Input`.
//!
//! Every physical control is a `Source`; `Bindings` maps sources to actions, so rebinding is a table edit.
//! Edges are latched between polls: a tap shorter than a frame still yields one held frame.
use crate::{types::*, ui::touch};
use sdl3::{
    event::{Event as Sdl, WindowEvent},
    gamepad::{Axis, Button, Gamepad, GamepadType},
    joystick::JoystickId,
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
    Melee,
    Heal,
    Walk,
    Crouch,
    Lamp,
    Pause,
    Confirm,
    Back,
    NavUp,
    NavDown,
    NavLeft,
    NavRight,
}
impl Action {
    pub const COUNT: usize = Action::NavRight as usize + 1;
    pub const ALL: [Action; Action::COUNT] = {
        use Action::*;
        [
            Forward, Backward, Left, Right, Jump, Interact, Grapple, Dodge, Fire, Aim, Melee, Heal,
            Walk, Crouch, Lamp, Pause, Confirm, Back, NavUp, NavDown, NavLeft, NavRight,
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
            (Grapple, K::Q),
            (Dodge, K::LShift),
            (Dodge, K::RShift),
            (Melee, K::F),
            (Heal, K::H),
            (Walk, K::LCtrl),
            (Crouch, K::C),
            (Lamp, K::L),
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
        ];
        let pad = [
            (Jump, B::South),
            (Dodge, B::East),
            (Interact, B::West),
            (Grapple, B::North),
            (Melee, B::RightShoulder),
            (Crouch, B::LeftShoulder),
            (Walk, B::LeftStick),
            (Heal, B::DPadUp),
            (Lamp, B::DPadDown),
            (Pause, B::Start),
            (Confirm, B::South),
            (Back, B::East),
            (NavUp, B::DPadUp),
            (NavDown, B::DPadDown),
            (NavLeft, B::DPadLeft),
            (NavRight, B::DPadRight),
        ];
        let mut all = vec![
            (Fire, Source::Mouse(M::Left)),
            (Aim, Source::Mouse(M::Right)),
            (Fire, Source::Trigger(Axis::TriggerRight)),
            (Aim, Source::Trigger(Axis::TriggerLeft)),
        ];
        all.extend(keys.map(|(a, k)| (a, Source::Key(k))));
        all.extend(pad.map(|(a, b)| (a, Source::Pad(b))));
        all.extend(
            touch::BUTTONS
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
#[derive(Clone, Copy, Debug, Default)]
pub struct TouchView {
    /// The touch controls are in use.
    pub active: bool,
    /// Stick centre and position, in virtual pixels.
    pub stick: Option<(Vec2, Vec2)>,
    /// Mask of pressed buttons, in `ui::touch::BUTTONS` order.
    pub down: u32,
    /// Mouse or menu finger in virtual pixels, and whether it is pressing.
    pub pointer: Option<(Vec2, bool)>,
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

#[derive(Clone, Copy, Debug, PartialEq)]
enum Role {
    Stick,
    Look,
    Button(usize),
    Pointer,
    /// The screen changed under the finger: ignored until lifted.
    Stale,
}
#[derive(Clone, Copy, Debug)]
struct Finger {
    id: u64,
    role: Role,
    pos: Vec2,
}

#[derive(Default)]
struct Touch {
    fingers: Vec<Finger>,
    /// Centre of the floating stick; it follows a thumb that drifts away.
    stick: Vec2,
    drag: Vec2,
    aim_on: bool,
}
impl Touch {
    fn role(&self, pos: Vec2, width: f32, gameplay: bool) -> Role {
        if !gameplay {
            return Role::Pointer;
        }
        if let Some(i) = touch::hit(pos, width) {
            return Role::Button(i);
        }
        let stick_free = !self.fingers.iter().any(|f| f.role == Role::Stick);
        if pos.x < width * touch::STICK_ZONE && stick_free {
            Role::Stick
        } else {
            Role::Look
        }
    }
    fn down(&mut self, id: u64, pos: Vec2, width: f32, gameplay: bool) -> Role {
        self.fingers.retain(|f| f.id != id);
        let role = self.role(pos, width, gameplay);
        if role == Role::Stick {
            self.stick = touch::clamp_stick(pos);
        }
        self.fingers.push(Finger { id, role, pos });
        role
    }
    fn moved(&mut self, id: u64, pos: Vec2) {
        let Some(f) = self.fingers.iter_mut().find(|f| f.id == id) else {
            return;
        };
        let delta = pos - f.pos;
        f.pos = pos;
        match f.role {
            Role::Look => self.drag += delta,
            Role::Button(i) if touch::BUTTONS[i].drags => self.drag += delta,
            Role::Stick => {
                let away = pos - self.stick;
                self.stick += away - away.clamp_length_max(touch::STICK_RADIUS);
            }
            _ => {}
        }
    }
    fn up(&mut self, id: u64) -> Option<Finger> {
        let i = self.fingers.iter().position(|f| f.id == id)?;
        Some(self.fingers.remove(i))
    }
    fn stick(&self) -> Option<(Vec2, Vec2)> {
        self.fingers
            .iter()
            .find(|f| f.role == Role::Stick)
            .map(|f| (self.stick, f.pos))
    }
    /// Movement, x right and y forward.
    fn movement(&self) -> Vec2 {
        self.stick().map_or(Vec2::ZERO, |(c, p)| {
            let v = (p - c) / touch::STICK_RADIUS;
            shape_stick(vec2(v.x, -v.y), 1.0)
        })
    }
    /// Fast swipes turn further than slow ones, so half a screen can cover a full turn.
    fn take_look(&mut self, dt: f32) -> Vec2 {
        let drag = std::mem::take(&mut self.drag);
        let speed = drag.length() / dt.max(1e-3);
        let gain = 1.0 + ((speed - 350.0) / 1600.0).clamp(0.0, 1.0) * 1.3;
        vec2(drag.x, -drag.y) * TOUCH_LOOK_SPEED * gain
    }
}

pub struct InputState {
    pub bindings: Bindings,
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
    nav: Repeater,
    touch: Touch,
    pads: Vec<(JoystickId, Gamepad)>,
    pad_style: PadStyle,
    pad_system: Option<sdl3::GamepadSubsystem>,
    cursor: Option<sdl3::mouse::MouseUtil>,
}

impl Default for InputState {
    fn default() -> Self {
        Self {
            bindings: Bindings::default(),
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
            nav: Repeater::default(),
            touch: Touch::default(),
            pads: vec![],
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
        let to_virtual = 720.0 / window.1.max(1) as f32;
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
        self.device = s.device();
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
        self.hits.clear();
        self.axes = [0.0; 6];
        self.pointer_down = false;
        self.pointer_hit = false;
        self.touch = Touch::default();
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
                self.pads.push((id, pad));
            }
            Some(Err(e)) => eprintln!("gamepad ignored: {e}"),
            None => {}
        }
    }
    fn disconnect(&mut self, id: JoystickId) {
        self.pads.retain(|(i, _)| *i != id);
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
        match self.touch.down(id, pos, self.width, self.gameplay) {
            Role::Button(i) => {
                let action = touch::BUTTONS[i].action;
                if action == Action::Aim {
                    self.touch.aim_on = !self.touch.aim_on;
                }
                self.press(Source::Touch(action));
            }
            Role::Pointer => self.point(pos, true),
            _ => {}
        }
    }
    fn finger_moved(&mut self, id: u64, pos: Vec2) {
        self.touch.moved(id, pos);
        let points = self
            .touch
            .fingers
            .iter()
            .any(|f| f.id == id && f.role == Role::Pointer);
        if points {
            self.pointer = Some(pos);
        }
    }
    fn finger_up(&mut self, id: u64, cancelled: bool) {
        match self.touch.up(id).map(|f| f.role) {
            Some(Role::Button(i)) => self.release(Source::Touch(touch::BUTTONS[i].action)),
            Some(Role::Pointer) => {
                self.pointer_down = false;
                if cancelled {
                    self.pointer = None;
                    self.pointer_hit = false;
                }
            }
            _ => {}
        }
    }

    /// Once per frame. `gameplay` = false in menus: only `nav`, `confirm`, `back` and `pause` report then.
    ///
    /// `nav` pulses for a single frame per menu step, x right and y up.
    pub fn poll(&mut self, dt: f32, gameplay: bool) -> Input {
        if gameplay != self.gameplay {
            self.change_mode(gameplay);
        }
        let mut btn = [Btn::default(); Action::COUNT];
        for a in Action::ALL {
            btn[a as usize] = self.button(a);
        }
        self.hits.clear();
        let at = |a: Action| btn[a as usize];
        let on = |a: Action| if at(a).held { 1.0 } else { 0.0 };
        let mut i = Input {
            pause: at(Action::Pause),
            device: self.device,
            ..Default::default()
        };
        if gameplay {
            let keys = vec2(
                on(Action::Right) - on(Action::Left),
                on(Action::Forward) - on(Action::Backward),
            );
            i.mv = (keys + self.pad_stick(Axis::LeftX, Axis::LeftY, 1.2) + self.touch.movement())
                .clamp_length_max(1.0);
            i.look = self.look(dt, at(Action::Aim).held);
            (i.jump, i.interact, i.grapple, i.dodge) = (
                at(Action::Jump),
                at(Action::Interact),
                at(Action::Grapple),
                at(Action::Dodge),
            );
            (i.fire, i.aim, i.melee, i.heal) = (
                at(Action::Fire),
                at(Action::Aim),
                at(Action::Melee),
                at(Action::Heal),
            );
            (i.walk, i.crouch, i.lamp) = (at(Action::Walk), at(Action::Crouch), at(Action::Lamp));
        } else {
            let keys = vec2(
                on(Action::NavRight) - on(Action::NavLeft),
                on(Action::NavUp) - on(Action::NavDown),
            );
            let dir = nav_direction(keys + self.pad_stick(Axis::LeftX, Axis::LeftY, 1.0));
            i.nav = self.nav.step(dir, dt);
            i.confirm = at(Action::Confirm);
            i.back = at(Action::Back);
        }
        self.mouse = Vec2::ZERO;
        self.pointer_shown = self.pointer_down || std::mem::take(&mut self.pointer_hit);
        if let Some(c) = &self.cursor {
            c.show_cursor(self.device == Device::KeyboardMouse);
        }
        i
    }

    fn change_mode(&mut self, gameplay: bool) {
        self.gameplay = gameplay;
        // Directions may stay held: nobody wants to press W again after closing a menu.
        self.stale = Action::ALL.map(|a| !a.is_direction());
        self.hits.clear();
        self.nav = Repeater {
            dir: Vec2::ZERO,
            wait: NAV_DELAY,
        };
        self.touch.aim_on = false;
        self.touch.drag = Vec2::ZERO;
        for f in &mut self.touch.fingers {
            f.role = Role::Stale;
        }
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
        // Aiming is a toggle on touch screens, and firing implies aiming: thumbs are scarce.
        if a == Action::Aim && self.device == Device::Touch {
            let firing = self.down.contains(&Source::Touch(Action::Fire));
            now = self.touch.aim_on || firing;
        }
        self.stale[n] &= now;
        now &= !self.stale[n];
        let before = std::mem::replace(&mut self.held[n], now);
        Btn {
            held: now,
            pressed: now && (hit || !before),
            released: before && !now,
        }
    }

    fn pad_stick(&self, x: Axis, y: Axis, exponent: f32) -> Vec2 {
        shape_stick(
            vec2(self.axes[x as usize], -self.axes[y as usize]),
            exponent,
        )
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
        pad + mouse + self.touch.take_look(dt)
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
    pub fn wants_mouse_capture(&self) -> bool {
        self.device != Device::Touch
    }
    /// For drawing the touch controls and pointing at menus.
    pub fn touch(&self) -> TouchView {
        let pressed = |a: Action| match a {
            Action::Aim => self.touch.aim_on,
            _ => self.down.contains(&Source::Touch(a)),
        };
        let down = touch::BUTTONS
            .iter()
            .enumerate()
            .fold(0, |m, (n, b)| m | (pressed(b.action) as u32) << n);
        TouchView {
            active: self.device == Device::Touch,
            stick: self.touch.stick(),
            down,
            pointer: self
                .pointer
                .filter(|_| !self.gameplay && self.device != Device::Gamepad)
                .map(|p| (p, self.pointer_shown)),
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
mod tests {
    use super::*;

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
    fn finger(id: u64, pos: Vec2, down: bool) -> Sdl {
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
    fn slide(id: u64, pos: Vec2) -> Sdl {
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
    fn playing() -> InputState {
        let mut s = InputState::default();
        s.poll(DT, true);
        s
    }
    fn button_at(a: Action) -> Vec2 {
        let b = touch::BUTTONS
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
    }

    #[test]
    fn rebinding_moves_a_key_between_actions() {
        let mut b = Bindings::default();
        b.rebind(Action::Jump, Source::Key(Scancode::F));
        assert_eq!(
            b.first(Action::Jump, Device::KeyboardMouse),
            Some(Source::Key(Scancode::F))
        );
        assert_eq!(b.first(Action::Melee, Device::KeyboardMouse), None);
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
    fn every_action_has_a_control_on_every_device() {
        let b = Bindings::default();
        for a in Action::ALL.into_iter().filter(|a| !a.is_direction()) {
            assert!(
                b.first(a, Device::KeyboardMouse).is_some(),
                "{a:?} on keyboard"
            );
            assert!(b.first(a, Device::Gamepad).is_some(), "{a:?} on gamepad");
            // Touch players walk by pushing the stick gently.
            if (a.is_gameplay() && a != Action::Walk) || a == Action::Pause {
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
}
