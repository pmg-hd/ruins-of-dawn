//! The big spider. It hangs from the roof by its thread, where anybody who looks up can see it, trembles when somebody comes, lets itself
//! down and then hunts on its feet. Under the open sky it sits on the floor instead.
use super::{
    Field, bodies::Act,
    guardian::{Guardian, Mode},
    nest,
    rig::{Joint, smooth},
    steer::flat,
};
use crate::{gpu::Gpu, render::Renderer, types::*};
use std::f32::consts::TAU;

/// Times the size of the small ones.
pub const SIZE: f32 = 1.75;
/// Middle of its body over the floor.
const TALL: f32 = 0.44;
/// Highest roof that it hangs from, and how far below it.
const ROOF: f32 = 9.0;
const SHORT: f32 = 0.9;
const TREMBLE: f32 = 0.7;
const DOWN: f32 = 4.2;
const SILK: Vec4 = Vec4::new(0.90, 0.92, 0.97, 0.55);

/// Where its body is now.
pub fn pose(g: &Guardian) -> Joint {
    let up = g.thread.map_or(0.0, |t| t[1]);
    let (act, k) = g.act();
    let speed = flat(g.velocity()).length();
    let (mut high, mut nod, mut ahead) = (TALL + 0.03 * (g.clock * 2.1).sin() + 0.04 * (g.clock * 19.0).sin().abs() * (speed / 3.0).min(1.0), 0.0, 0.0);
    match act {
        // Rears up with its front legs in the air.
        Act::Windup => (high, nod, ahead) = (high + 0.10 * smooth(k * 1.6), -0.55 * smooth(k * 1.6), -0.18 * smooth(k * 1.6)),
        Act::Strike => (high, nod) = (high + 0.45 * (k * std::f32::consts::PI).sin(), -0.45 + 0.9 * k),
        Act::Reel => (high, nod) = (high - 0.14 * (1.0 - k), 0.25 * (1.0 - k)),
        _ => {}
    }
    let shiver = if g.mode == Mode::Assemble && g.t < TREMBLE { (g.t * 70.0).sin() * 0.05 } else { 0.0 };
    // On its thread it hangs head down.
    let hang = smooth(up / 1.2);
    let turn = Quat::from_rotation_y(g.yaw + hang * 0.3 * (g.clock * 0.7).sin() + shiver) * Quat::from_rotation_x(nod + 1.25 * hang);
    Joint::new(g.pos + Vec3::Y * (high + up) + yaw_dir(g.yaw) * ahead + Vec3::X * shiver * 0.4, turn)
}

impl Guardian {
    /// Waits. The roof is felt out once.
    pub(super) fn hang(&mut self, f: &Field) {
        if self.thread.is_none() {
            let roof = f.ph.ray(self.pos + Vec3::Y * 0.8, Vec3::Y, ROOF).map_or(0.0, |h| h.t + 0.8);
            let long = if roof > 2.6 { roof - TALL - SHORT } else { 0.0 };
            self.thread = Some([long, long]);
            self.rig = super::rig::Rig::new(&[pose(self)], self.pos);
        }
    }
    /// True once it stands on the floor.
    pub(super) fn descend(&mut self, f: &mut Field) -> bool {
        self.hang(f);
        let t = self.t;
        let Some([_, left]) = &mut self.thread else { return true };
        if t > TREMBLE {
            *left = (*left - DOWN * f.dt).max(0.0);
        }
        *left == 0.0 && t > TREMBLE
    }
}

pub struct Body {
    trunk: MeshId,
    leg: MeshId,
}
impl Body {
    pub fn new(gpu: &Gpu, r: &mut Renderer) -> Self {
        let mat = r.add_material(gpu, &Material { outline: 0.002, shade: vec3(0.60, 0.54, 0.72), ..Default::default() });
        let [trunk, leg] = [nest::shell(true), nest::leg()].map(|f| r.add_mesh(gpu, &f.build(mat, mat)));
        Self { trunk, leg }
    }

    pub fn draw(&self, g: &Guardian, f: &mut Frame) {
        let body = g.rig.joint(0);
        let (act, k) = g.act();
        let (dissolve, flash) = (g.dissolve(), g.flash * 0.25);
        let dead = if g.mode == Mode::Dying { smooth(g.t * 3.0) } else { 0.0 };
        let up = g.thread.map_or(0.0, |t| t[1]);
        let hang = smooth(up / 1.2);
        let roll = Quat::from_rotation_z(dead * 3.0);
        let xf = Mat4::from_scale_rotation_translation(Vec3::splat(SIZE), body.rot * roll, body.pos);
        let tint = vec4(0.62, 0.55, 0.66, 1.0);
        let mut put = |mesh, m| f.draws.push(Draw { dissolve, flash, tint, ..Draw::new(mesh, m) });
        put(self.trunk, xf);
        let pace = flat(g.velocity()).length();
        let gait = g.clock * (4.0 + 5.0 * pace);
        for side in [-1.0, 1.0] {
            for j in 0..4 {
                let n = j as f32 - 1.5;
                let beat = (gait + j as f32 * std::f32::consts::PI + if side > 0.0 { std::f32::consts::FRAC_PI_2 } else { 0.0 }).sin() * (pace / 2.0).min(1.0) * (1.0 - dead);
                // The front pair is raised before the leap.
                let raised = if j == 3 && act == Act::Windup { smooth(k * 1.6) } else { 0.0 };
                let fold = 0.95 * dead + 0.55 * hang;
                let hip = xf * Mat4::from_translation(vec3(0.13 * side, 0.0, n * 0.12)) * Mat4::from_scale(vec3(side, 1.0, 1.0));
                let turn = Quat::from_rotation_y(-0.36 * n + 0.22 * beat * side) * Quat::from_rotation_z(0.30 * beat.max(0.0) + 0.9 * raised - fold);
                put(self.leg, hip * Mat4::from_scale_rotation_translation(Vec3::splat(1.25), turn, Vec3::ZERO));
            }
        }
        let mut silk = |from: Vec3, to: Vec3, width: f32| {
            f.particles.push(Particle { pos: from, size: width, rot: 0.0, color: SILK, sprite: Sprite::Beam, additive: false, stretch: to - from });
        };
        // The thread, and the web that it is made fast to, stay there for a while.
        if let Some([long, left]) = g.thread.filter(|t| t[0] > 0.0) {
            let roof = g.pos_of_thread() + Vec3::Y * (TALL + SHORT + long);
            if left > 0.05 {
                silk(body.pos, roof, 0.03);
            }
            let spoke = |n: usize, r: f32| roof + yaw_dir(n as f32 / 7.0 * TAU) * r - Vec3::Y * 0.06;
            for n in 0..7 {
                silk(roof, spoke(n, 1.0), 0.022);
                for r in [0.4, 0.75] {
                    silk(spoke(n, r), spoke(n + 1, r), 0.018);
                }
            }
        }
    }
}
