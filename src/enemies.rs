//! Stone temple guardians and the Colossus.
use crate::{gpu::Gpu, render::Renderer, types::*, world::{World, physics::Physics}};
#[derive(Default)] pub struct Enemies;
impl Enemies {
    pub fn new(_gpu: &Gpu, _r: &mut Renderer) -> Self { Self }
    pub fn update(&mut self, _dt: f32, _player: Vec3, _w: &World, _ph: &Physics, _ev: &mut Vec<Event>) {}
    pub fn targets(&self) -> Vec<Target> { vec![] }
    pub fn alive(&self) -> usize { 0 }
    pub fn in_combat(&self) -> bool { false }
    /// (name as i18n key, health 0..1, phase)
    pub fn boss(&self) -> Option<(&'static str, f32, u8)> { None }
    pub fn reset(&mut self, _checkpoint: u32) {}
    pub fn draw(&self, _f: &mut Frame) {}
}
