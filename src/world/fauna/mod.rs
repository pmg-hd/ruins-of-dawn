//! Small animals that make the islands feel alive. They only decorate: nothing here touches Kaia, the enemies or the puzzles.
use super::{level::build::Level, physics::Physics};
use crate::{gpu::Gpu, render::Renderer, types::*};

#[derive(Default)]
pub struct Fauna {}

impl Fauna {
    /// Chooses who lives where.
    pub fn new(_level: &Level, _ph: &Physics) -> Self {
        Self {}
    }

    pub fn upload(&mut self, _gpu: &Gpu, _r: &mut Renderer) {}

    /// One fixed step. `ev` tells what makes noise.
    pub fn update(&mut self, _dt: f32, _guest: &Presence, _wind: Vec3, _ph: &Physics, _ev: &mut Vec<Event>) {}

    /// Loud things that happened in this step.
    pub fn hear(&mut self, _ev: &[Event]) {}

    pub fn draw(&self, _f: &mut Frame) {}
}
