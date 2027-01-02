//! Her flashlight: where it points, and what its light looks like in the air.
use crate::{player::Player, types::*};

/// Off the strap on her shoulder, along the view but never behind her back.
pub fn aim(old: Option<Torch>, p: &Player, cam: &Camera, dt: f32) -> Option<Torch> {
    if !p.lamp || p.hp <= 0.0 {
        return None;
    }
    let front = yaw_dir(p.yaw);
    let view = (cam.target - cam.eye).normalize_or(front);
    let flat = view.with_y(0.0).normalize_or(front);
    // Turned to the camera she lights what is ahead of her instead.
    let ahead = flat.dot(front);
    let side = flat - front * ahead;
    let wish = if ahead < 0.2 { (front * 0.2 + side.normalize_or_zero() * 0.98 * (1.0 - ((-ahead - 0.2) * 1.4).clamp(0.0, 1.0)) + front * (-ahead).max(0.0)).normalize_or(front) } else { flat };
    let wish = (wish * view.with_y(0.0).length().max(0.3) + Vec3::Y * view.y).normalize();
    let dir = old.map_or(wish, |t| t.dir.lerp(wish, 1.0 - (-dt * 14.0).exp()).normalize_or(wish));
    let low = if p.state == MoveState::Swim { 0.45 } else if p.crouching { 0.8 } else { 1.34 };
    Some(Torch { pos: p.pos + Vec3::Y * low + front * 0.24 + front.cross(Vec3::Y) * 0.14, dir })
}

/// The cone in the air: soft where the place is dark or the air is wet, and hardly there in the sun.
pub fn draw(t: &Torch, f: &mut Frame) {
    let light = (f.env.ambient.element_sum() + f.env.sun_color.element_sum() * 0.5) / 4.0;
    let thick = (1.0 - light * 1.15).clamp(0.05, 1.0) + 0.35 * f.air.sky.rain.max(f.immersion);
    let wide = (1.0 / (Torch::EDGE * Torch::EDGE) - 1.0f32).sqrt();
    let warm = vec3(1.0, 0.92, 0.74);
    for k in 1..=11 {
        let d = 0.35 + (k as f32 / 11.0).powf(1.5) * 9.5;
        let fade = 1.0 - k as f32 / 12.5;
        let pos = t.pos + t.dir * d;
        f.particles.push(Particle { pos, size: d * wide * 0.95, rot: 0.0, color: warm.extend(0.055 * thick * fade), sprite: Sprite::Soft, additive: true, stretch: Vec3::ZERO });
    }
    f.particles.push(Particle { pos: t.pos, size: 0.11, rot: 0.0, color: warm.extend(0.8), sprite: Sprite::Spark, additive: true, stretch: Vec3::ZERO });
    // Dust that drifts through the light.
    let (x, y) = t.dir.any_orthonormal_pair();
    for i in 0..34 {
        let h = |k: i32| crate::world::terrain::hash(i, k, 823);
        let d = 0.8 + 7.5 * h(1);
        let turn = h(2) * std::f32::consts::TAU + f.time * (0.12 + 0.2 * h(3));
        let r = d * wide * h(4).sqrt() * 0.85;
        let pos = t.pos + t.dir * (d + (f.time * 0.3 + h(5) * 6.0).sin() * 0.3) + (x * turn.cos() + y * turn.sin()) * r + f.air.wind * 0.05 * (f.time * 0.8 + h(6) * 9.0).sin();
        f.particles.push(Particle { pos, size: 0.006 + 0.008 * h(7), rot: 0.0, color: warm.extend(0.5 * thick * h(8)), sprite: Sprite::Soft, additive: true, stretch: Vec3::ZERO });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_never_shines_backwards() {
        let mut p = Player::new(Vec3::ZERO, 0.0);
        assert!(aim(None, &p, &Camera::default(), 1.0).is_none());
        p.lamp = true;
        for k in 0..32 {
            let view = yaw_dir(k as f32 * 0.2) - Vec3::Y * 0.1;
            let t = aim(None, &p, &Camera { eye: -view * 4.0, target: Vec3::ZERO, ..Default::default() }, 1.0).unwrap();
            assert!(t.dir.is_normalized() && t.dir.dot(yaw_dir(p.yaw)) > 0.1, "{k}: {}", t.dir);
        }
        let t = Torch { pos: Vec3::ZERO, dir: Vec3::Z };
        assert!(t.lights(Vec3::Z * 9.0, 0.3) && !t.lights(Vec3::X * 9.0, 0.3) && !t.lights(Vec3::Z * 60.0, 0.3));
    }
}
