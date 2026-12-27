//! Things that hurt after they leave the attacker: bolts, shockwaves, rolling boulders, and the ground markers that announce blows.
use super::{Field, steer::{self, flat}};
use crate::types::*;

pub const PLAYER_HEIGHT: f32 = 1.7;
/// A wave passes under feet that are at least this high.
pub const WAVE_HEIGHT: f32 = 0.45;
const WAVE_THICKNESS: f32 = 0.5;

#[derive(Clone, Debug)]
pub struct Bolt {
    pub pos: Vec3,
    pub vel: Vec3,
    pub life: f32,
    pub damage: f32,
    /// Bullet of a pistol instead of light.
    pub lead: bool,
}
#[derive(Clone, Debug)]
pub struct Wave {
    pub center: Vec3,
    pub radius: f32,
    pub speed: f32,
    pub max: f32,
    pub damage: f32,
    pub hit: bool,
}
#[derive(Clone, Debug)]
pub struct Boulder {
    pub pos: Vec3,
    pub vel: Vec3,
    pub radius: f32,
    pub rot: Quat,
    pub life: f32,
    pub damage: f32,
    pub hit: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    Circle,
    /// Front of the Colossus, `colossus::SWEEP_HALF` to each side of the marker's yaw.
    Sector,
}
/// Visual warning on the floor. It fills up and vanishes when the blow lands.
#[derive(Clone, Debug)]
pub struct Marker {
    pub owner: u32,
    pub center: Vec3,
    pub yaw: f32,
    pub radius: f32,
    pub shape: Shape,
    pub t: f32,
    pub time: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Hazards {
    pub bolts: Vec<Bolt>,
    pub waves: Vec<Wave>,
    pub boulders: Vec<Boulder>,
    pub markers: Vec<Marker>,
}

impl Hazards {
    pub fn clear(&mut self) {
        *self = Self::default();
    }
    /// Removes the warnings of an attacker that got interrupted.
    pub fn cancel(&mut self, owner: u32) {
        self.markers.retain(|m| m.owner != owner);
    }
    pub fn wave(&mut self, center: Vec3, max: f32, damage: f32) {
        self.waves.push(Wave { center, radius: 0.6, speed: 8.5, max, damage, hit: false });
    }
    pub fn marker(&mut self, owner: u32, center: Vec3, radius: f32, time: f32) {
        self.markers.push(Marker { owner, center, yaw: 0.0, radius, shape: Shape::Circle, t: 0.0, time });
    }

    pub fn update(&mut self, f: &mut Field) {
        let dt = f.dt;
        self.markers.iter_mut().for_each(|m| m.t += dt);
        self.markers.retain(|m| m.t < m.time);
        self.bolts.retain_mut(|b| b.advance(f));
        self.waves.retain_mut(|w| w.advance(f));
        self.boulders.retain_mut(|b| b.advance(f));
    }
}

/// Distance from a point to the vertical axis of the player.
fn body_distance(player: Vec3, p: Vec3) -> f32 {
    let y = p.y.clamp(player.y + 0.2, player.y + PLAYER_HEIGHT - 0.2);
    p.distance(vec3(player.x, y, player.z))
}

impl Bolt {
    fn advance(&mut self, f: &mut Field) -> bool {
        let step = self.vel * f.dt;
        let len = step.length().max(1e-4);
        let dir = step / len;
        // Swept test: a bolt covers 0.4 m per step.
        let near = self.pos + dir * (f.player + Vec3::Y - self.pos).dot(dir).clamp(0.0, len);
        let gap = body_distance(f.player, near);
        if gap < 1.2 {
            *f.near_miss = true;
        }
        if gap < 0.42 {
            f.hurt(self.damage, self.pos - dir);
            f.burst(Burst::Impact, near, -dir);
            return false;
        }
        if let Some(h) = f.ph.ray(self.pos, dir, len + 0.1) {
            f.burst(Burst::Impact, h.point, h.normal);
            return false;
        }
        self.pos += step;
        self.life -= f.dt;
        self.life > 0.0
    }
}

impl Wave {
    pub fn fade(&self) -> f32 {
        ((self.max - self.radius) / (self.max * 0.35)).clamp(0.0, 1.0)
    }
    fn advance(&mut self, f: &mut Field) -> bool {
        self.radius += self.speed * f.dt;
        let gap = (flat(f.player - self.center).length() - self.radius).abs();
        let height = f.player.y - self.center.y;
        if gap < WAVE_THICKNESS && (-1.0..WAVE_HEIGHT).contains(&height) {
            if !self.hit {
                f.hurt(self.damage, self.center);
            }
            self.hit = true;
        }
        self.radius < self.max
    }
}

impl Boulder {
    fn advance(&mut self, f: &mut Field) -> bool {
        let dir = flat(self.vel).normalize_or(Vec3::Z);
        self.vel.y -= 18.0 * f.dt;
        self.pos += self.vel * f.dt;
        if let Some(y) = steer::ground(f.ph, self.pos, 2.0).filter(|y| self.pos.y - self.radius <= *y) {
            if self.vel.y < -5.0 {
                f.burst(Burst::Dust, vec3(self.pos.x, y, self.pos.z), Vec3::Y);
                f.ev.push(Event::Shake(0.12));
            }
            self.pos.y = y + self.radius;
            self.vel.y = if self.vel.y < -4.0 { -self.vel.y * 0.25 } else { 0.0 };
        }
        let speed = flat(self.vel).length();
        self.rot = (Quat::from_axis_angle(Vec3::Y.cross(dir), speed / self.radius * f.dt) * self.rot).normalize();
        self.life -= f.dt;

        let gap = body_distance(f.player, self.pos) - self.radius;
        if gap < 1.0 {
            *f.near_miss = true;
        }
        if gap < 0.25 && !self.hit {
            self.hit = true;
            f.hurt(self.damage, self.pos);
        }
        let blocked = f.ph.ray(self.pos, dir, self.radius + 0.2).is_some();
        let outside = f.arena.is_some_and(|(c, r)| flat(self.pos - c).length() > r + 1.0);
        if self.life > 0.0 && !blocked && !outside {
            return true;
        }
        f.burst(Burst::Explosion, self.pos, Vec3::Y * 0.4);
        f.sfx(Sfx::EnemyHit, self.pos);
        false
    }
}
