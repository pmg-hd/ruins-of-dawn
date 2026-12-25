//! Aether pistols, lock-on, melee and perfect dodge.
use crate::{character::Kaia, enemies::Enemies, gpu::Gpu, player::Player, render::Renderer, types::*, world::physics::Physics};
#[derive(Default)] pub struct Combat { /// Aimed point: feeds `Player`, `AnimInput` and the camera.
    pub aim: Option<Vec3>, pub locked: Option<u32>, pub heat: f32, /// 0..1; when full it allows slow motion.
    pub focus: f32, pub fired: bool }
impl Combat {
    pub fn new(_gpu: &Gpu, _r: &mut Renderer) -> Self { Self::default() }
    pub fn update(&mut self, _dt: f32, _i: &Input, _p: &mut Player, _cam: &Camera, _e: &mut Enemies, _ph: &Physics, _ev: &mut Vec<Event>) {}
    /// Pistols in hand or holstered, tracers, flashes and the grapple rope.
    pub fn draw(&self, _k: &Kaia, _p: &Player, _f: &mut Frame) {}
}
