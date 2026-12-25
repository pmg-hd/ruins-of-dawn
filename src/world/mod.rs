//! Level: geometry, collision, ledges, interactive objects and environment.
pub mod physics;
use crate::{gpu::Gpu, render::Renderer, types::*};
use physics::{ColId, Physics};
/// Grabbable edge from `a` to `b`. `normal` points out of the wall, towards whoever hangs.
#[derive(Clone, Copy, Debug)] pub struct Ledge { pub a: Vec3, pub b: Vec3, pub normal: Vec3, /// She can climb on top.
    pub top: bool, /// She slips when grabbing it and the player must react.
    pub slippery: bool, pub col: Option<ColId> }
/// Climbable surface (vines): centre, half width along `right`, half height.
#[derive(Clone, Copy, Debug)] pub struct ClimbWall { pub center: Vec3, pub normal: Vec3, pub half_w: f32, pub half_h: f32, pub top_exit: bool }
#[derive(Clone, Copy, Debug)] pub struct GrapplePoint { pub pos: Vec3, pub rope: f32 }
#[derive(Clone, Copy, Debug)] pub struct Pole { pub a: Vec3, pub b: Vec3 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum UseKind { Lever, Chest, Shrine, Relic }
#[derive(Clone, Copy, Debug)] pub struct Usable { pub id: u32, pub kind: UseKind, pub pos: Vec3, pub facing: Vec3, pub enabled: bool }
/// Pushable block resting on the floor.
#[derive(Clone, Copy, Debug)] pub struct Block { pub id: u32, pub pos: Vec3, pub half: Vec3, pub col: ColId }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum SpawnKind { Sentinel, Archer, Brute, Colossus }
#[derive(Clone, Copy, Debug)] pub struct Spawn { pub kind: SpawnKind, pub pos: Vec3, pub yaw: f32, /// Activated by `Event::Trigger(zone)`.
    pub zone: u32 }
#[derive(Clone, Copy, Debug)] pub struct Checkpoint { pub id: u32, pub pos: Vec3, pub yaw: f32 }
/// Optional fixed framing inside a zone.
#[derive(Clone, Copy, Debug)] pub struct CameraHint { pub min: Vec3, pub max: Vec3, pub dir: Vec3, pub dist: f32, pub fov: f32 }
#[derive(Default)]
pub struct World { pub ledges: Vec<Ledge>, pub walls: Vec<ClimbWall>, pub grapples: Vec<GrapplePoint>, pub poles: Vec<Pole>, pub usables: Vec<Usable>,
    pub blocks: Vec<Block>, pub spawns: Vec<Spawn>, pub checkpoints: Vec<Checkpoint>, pub camera_hints: Vec<CameraHint>, pub env: Environment,
    pub wind: Vec3, /// i18n key.
    pub objective: &'static str, pub boss_center: Vec3, pub boss_radius: f32 }
impl World {
    pub fn new(_gpu: &Gpu, _r: &mut Renderer, _ph: &mut Physics) -> Self {
        Self { checkpoints: vec![Checkpoint { id: 0, pos: Vec3::ZERO, yaw: 0.0 }], ..Default::default() }
    }
    /// Moves doors and platforms, detects zones, plates, gems and falls; reacts to `events` and appends its own.
    pub fn update(&mut self, _dt: f32, _ph: &mut Physics, _player: Vec3, _enemies_alive: usize, _events: &mut Vec<Event>) {}
    pub fn use_item(&mut self, _id: u32, _events: &mut Vec<Event>) {}
    /// Returns how far it really moved (it collides with walls and other blocks).
    pub fn push_block(&mut self, _id: u32, _delta: Vec3, _ph: &mut Physics) -> Vec3 { Vec3::ZERO }
    pub fn kill_y(&self, _pos: Vec3) -> f32 { -40.0 }
    /// Restores the world state for that checkpoint.
    pub fn restore(&mut self, _checkpoint: u32, _ph: &mut Physics) {}
    pub fn draw(&self, _f: &mut Frame) {}
}
