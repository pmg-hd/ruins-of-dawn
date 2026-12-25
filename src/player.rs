//! Kaia controller: run, jump, ledges, climb, grapple, poles, push and dodge.
use crate::{types::*, world::{World, physics::Physics}};
pub struct Player { pub pos: Vec3, pub vel: Vec3, pub yaw: f32, /// Full body tilt (swinging).
    pub tilt: Quat, pub state: MoveState, pub hp: f32, pub medkits: u32, pub gems: u32, pub secrets: u32, pub invulnerable: f32,
    pub anim: AnimInput, /// Grapple end while active.
    pub rope: Option<Vec3>, /// Available action for the UI (i18n key).
    pub prompt: Option<&'static str>, pub lamp: bool }
impl Player {
    pub fn new(pos: Vec3, yaw: f32) -> Self { Self { pos, vel: Vec3::ZERO, yaw, tilt: Quat::IDENTITY, state: MoveState::Ground, hp: 1.0, medkits: 2, gems: 0,
        secrets: 0, invulnerable: 0.0, anim: AnimInput::default(), rope: None, prompt: None, lamp: false } }
    pub fn rot(&self) -> Quat { self.tilt * Quat::from_rotation_y(self.yaw) }
    pub fn chest(&self) -> Vec3 { self.pos + Vec3::Y * 1.15 }
    /// `cam_yaw` orients movement; `aim` comes from `Combat` and enables strafing.
    pub fn update(&mut self, dt: f32, i: &Input, cam_yaw: f32, aim: Option<Vec3>, w: &mut World, ph: &mut Physics, ev: &mut Vec<Event>) {
        let _ = (w, ph, ev);
        let d = yaw_dir(cam_yaw) * i.mv.y - yaw_dir(cam_yaw + std::f32::consts::FRAC_PI_2) * i.mv.x;
        self.pos += d * 5.0 * dt;
        if d.length() > 0.05 { self.yaw = dir_yaw(d) }
        self.anim = AnimInput { speed: d.length() * 5.0, aim, hp: self.hp, ..Default::default() };
    }
    pub fn hurt(&mut self, amount: f32, _from: Vec3, _ev: &mut Vec<Event>) { self.hp = (self.hp - amount).max(0.0) }
    pub fn respawn(&mut self, pos: Vec3, yaw: f32) { *self = Self { gems: self.gems, secrets: self.secrets, medkits: self.medkits.max(1), ..Self::new(pos, yaw) } }
}
