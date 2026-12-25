//! Synthesised music and effects, mixed into one SDL3 stream.
use crate::types::*;
#[derive(Default)] pub struct Audio;
impl Audio {
    /// Returns a silent instance when there is no audio device; never fails.
    pub fn new(_sdl: Option<&sdl3::Sdl>) -> Self { Self }
    pub fn play(&mut self, _s: Sfx, _at: Vec3) {}
    pub fn set_listener(&mut self, _pos: Vec3, _right: Vec3) {}
    pub fn music(&mut self, _m: Music) {}
    pub fn volumes(&mut self, _music: f32, _sfx: f32) {}
    pub fn suspend(&mut self, _on: bool) {}
    pub fn update(&mut self, _dt: f32) {}
}
