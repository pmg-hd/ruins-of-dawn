//! Keyboard, mouse, gamepad and touch -> `Input`.
use crate::types::*;
#[derive(Default)] pub struct InputState { cur: Input }
impl InputState {
    pub fn new(_sdl: Option<&sdl3::Sdl>) -> Self { Self::default() }
    pub fn event(&mut self, _e: &sdl3::event::Event, _window: (u32, u32)) {}
    /// Once per frame. `gameplay` = false in menus.
    pub fn poll(&mut self, _dt: f32, _gameplay: bool) -> Input { self.cur.clone() }
    pub fn rumble(&mut self, _strength: f32, _seconds: f32) {}
    pub fn wants_mouse_capture(&self) -> bool { false }
    /// For drawing the touch controls.
    pub fn touch(&self) -> TouchView { TouchView::default() }
}
#[derive(Clone, Copy, Debug, Default)] pub struct TouchView { pub active: bool, /// Stick centre and position, in virtual pixels.
    pub stick: Option<(Vec2, Vec2)>, /// Mask of pressed buttons, in `ui::touch::BUTTONS` order.
    pub down: u32 }
