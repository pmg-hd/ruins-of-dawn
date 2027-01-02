//! Ground probing and local steering: guardians never step off an edge or into a wall.
use crate::{types::*, world::physics::Physics};

/// Largest step up or down that a guardian accepts.
const STEP_HEIGHT: f32 = 0.7;
const CHEST: f32 = 0.9;

/// Ground height below `p`, searching from a bit above it. `None` over a drop.
pub fn ground(ph: &Physics, p: Vec3, down: f32) -> Option<f32> {
    let up = 1.2;
    ph.ray(p + Vec3::Y * up, Vec3::NEG_Y, up + down).map(|h| h.point.y)
}

/// Whether the segment is free of world geometry.
pub fn visible(ph: &Physics, from: Vec3, to: Vec3) -> bool {
    let d = to - from;
    let len = d.length();
    len < 0.1 || ph.ray(from, d / len, len - 0.05).is_none()
}

/// Whether a body of that radius standing at `p` can advance towards `dir`.
pub fn clear(ph: &Physics, p: Vec3, dir: Vec3, radius: f32) -> bool {
    let reach = radius + 0.55;
    let side = Vec3::Y.cross(dir) * radius * 0.8;
    let chest = p + Vec3::Y * CHEST;
    if [Vec3::ZERO, side, -side].iter().any(|s| ph.ray(chest + *s, dir, reach).is_some()) {
        return false;
    }
    // Without any ground under the body itself there is no floor to respect.
    let Some(here) = ground(ph, p, 4.0) else { return true };
    let step = |q: Vec3| ground(ph, vec3(q.x, here, q.z), STEP_HEIGHT)
        .is_some_and(|y| (y - here).abs() <= STEP_HEIGHT && (!ph.drowned(q.with_y(y)) || ph.drowned(p.with_y(here))));
    step(p + dir * reach) && step(p + dir * reach * 0.5)
}

/// Direction closest to `want` that is clear, probing alternately to both sides. `side` remembers the last detour so the guardian does
/// not hesitate between left and right.
pub fn steer(ph: &Physics, p: Vec3, want: Vec3, radius: f32, side: &mut f32) -> Vec3 {
    if clear(ph, p, want, radius) {
        return want;
    }
    for angle in [0.5f32, 1.0, 1.5, 2.1] {
        for s in [*side, -*side] {
            let d = Quat::from_rotation_y(angle * s) * want;
            if clear(ph, p, d, radius) {
                *side = s;
                return d;
            }
        }
    }
    Vec3::ZERO
}

pub fn flat(v: Vec3) -> Vec3 {
    vec3(v.x, 0.0, v.z)
}

/// Turns `yaw` towards `goal` by at most `max` radians.
pub fn turn_towards(yaw: f32, goal: f32, max: f32) -> f32 {
    yaw + angle_diff(yaw, goal).clamp(-max, max)
}
pub fn angle_diff(from: f32, to: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    (to - from + PI).rem_euclid(TAU) - PI
}
