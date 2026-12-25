//! Title, HUD, dialogue, pause, options, touch controls and credits. All text goes through `i18n::t`.
use crate::{gpu::Gpu, i18n::Lang, input::TouchView, render::{Quality, Renderer}, types::*};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)] pub enum Screen { #[default] Title, Play, Pause, Options, Controls, Dead, Ending }
#[derive(Clone, Copy, Debug, PartialEq)] pub enum UiAction { NewGame, Resume, RestartCheckpoint, QuitToTitle, Exit, Quality(Quality), Volume { music: f32, sfx: f32 }, Sensitivity(f32), InvertY(bool), Language(Lang) }
/// What the HUD shows. `prompt`, `objective` and the boss name are i18n keys.
#[derive(Clone, Debug, Default)] pub struct Hud { pub hp: f32, pub medkits: u32, pub gems: u32, pub secrets: u32, pub focus: f32, pub heat: f32,
    pub prompt: Option<&'static str>, pub objective: &'static str, pub boss: Option<(&'static str, f32, u8)>, /// Locked target in virtual pixels, and its health.
    pub lock: Option<(Vec2, f32)>, pub reticle: bool, pub fps: f32 }
#[derive(Default)] pub struct Ui { pub screen: Screen }
impl Ui {
    pub fn new(_gpu: &Gpu, _r: &mut Renderer) -> Self { Self::default() }
    pub fn say(&mut self, _line: &'static str) {}
    pub fn hint(&mut self, _line: &'static str) {}
    pub fn talking(&self) -> bool { false }
    pub fn update(&mut self, _dt: f32, i: &Input, ev: &mut Vec<Event>) -> Vec<UiAction> {
        let _ = ev;
        if self.screen == Screen::Title && i.confirm.pressed { self.screen = Screen::Play; return vec![UiAction::NewGame] }
        vec![]
    }
    pub fn draw(&self, _f: &mut UiFrame, _aspect: f32, _hud: &Hud, _touch: &TouchView, _device: Device) {}
}
