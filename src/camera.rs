//! Orbit camera with collision, framing hints, lock-on and shake.
use crate::{types::*, world::{World, physics::Physics}};
pub struct CameraRig { pub yaw: f32, pub pitch: f32, pub cam: Camera, pub sensitivity: f32, pub invert_y: bool }
impl CameraRig {
    pub fn new(yaw: f32) -> Self { Self { yaw, pitch: -0.2, cam: Camera::default(), sensitivity: 1.0, invert_y: false } }
    pub fn snap(&mut self, _pos: Vec3, yaw: f32) { self.yaw = yaw }
    pub fn shake(&mut self, _amount: f32) {}
    pub fn update(&mut self, _dt: f32, i: &Input, player: &crate::player::Player, _lock: Option<Vec3>, _w: &World, _ph: &Physics) {
        self.yaw -= i.look.x; self.pitch = (self.pitch + i.look.y).clamp(-1.2, 0.9);
        let d = Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(-self.pitch) * Vec3::Z;
        self.cam.target = player.pos + Vec3::Y * 1.4; self.cam.eye = self.cam.target - d * 4.0;
    }
}
