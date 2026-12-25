//! Camera frustum and sun shadow cascades.
use super::{Settings, store::Sphere, uniforms::*};
use crate::types::*;
use glam::camera::rh::{proj::directx::orthographic, view::look_to_mat4};

/// Clip volume as inward-facing planes (xyz = normal, w = distance).
pub struct Frustum([Vec4; 6]);

impl Frustum {
    pub fn new(view_proj: &Mat4) -> Self {
        let m = view_proj.transpose();
        let (x, y, z, w) = (m.x_axis, m.y_axis, m.z_axis, m.w_axis);
        Self([w + x, w - x, w + y, w - y, z, w - z].map(|p| p / p.truncate().length().max(1e-6)))
    }

    pub fn contains(&self, s: &Sphere) -> bool {
        self.0.iter().all(|p| p.truncate().dot(s.center) + p.w > -s.radius)
    }

    /// Ignores the near plane: things behind the light still cast shadows into the volume.
    pub fn casts_into(&self, s: &Sphere) -> bool {
        self.0.iter().enumerate().all(|(i, p)| i == 4 || p.truncate().dot(s.center) + p.w > -s.radius)
    }
}

pub struct Cascade {
    pub view_proj: Mat4,
    pub center: Vec3,
    pub radius: f32,
    /// Metres covered by one shadow texel.
    pub texel: f32,
}

/// Radius of each cascade, in metres. The near one keeps the shadows of the player crisp.
pub const CASCADE_RADIUS: [f32; CASCADES] = [11.0, 58.0];
const CASTER_RANGE: f32 = 160.0;

/// Direction towards the sun.
pub fn to_sun(env: &Environment) -> Vec3 {
    let d = (-env.sun_dir).normalize_or(Vec3::Y);
    // A sun on the horizon would stretch shadows to infinity.
    vec3(d.x, d.y.max(0.12), d.z).normalize()
}

pub fn cascades(f: &Frame, size: u32) -> [Cascade; CASCADES] {
    let sun = to_sun(&f.env);
    let forward = (f.camera.target - f.camera.eye).with_y(0.0).normalize_or_zero();
    std::array::from_fn(|i| {
        let radius = CASCADE_RADIUS[i];
        let up = if sun.y > 0.98 { Vec3::Z } else { Vec3::Y };
        let rot = look_to_mat4(Vec3::ZERO, -sun, up);
        let texel = 2.0 * radius / size as f32;
        // Moving in whole texels keeps the shadow edges from shimmering.
        let wanted = f.player_pos + Vec3::Y + forward * radius * 0.45;
        let snapped = (rot.transform_point3(wanted) / texel).round() * texel;
        let center = rot.inverse().transform_point3(snapped);
        let view = look_to_mat4(center + sun * CASTER_RANGE, -sun, up);
        let proj = orthographic(-radius, radius, -radius, radius, 0.0, CASTER_RANGE + radius * 1.6);
        Cascade { view_proj: proj * view, center, radius, texel }
    })
}

/// The lights that matter most around the player, brightest and closest first.
fn pick_lights(f: &Frame) -> Vec<LightU> {
    let mut v: Vec<(f32, &PointLight)> = f
        .lights
        .iter()
        .filter(|l| l.radius > 0.0)
        .map(|l| (l.pos.distance(f.player_pos).min(l.pos.distance(f.camera.eye)) - l.radius, l))
        .collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    v.iter()
        .take(MAX_LIGHTS)
        .map(|(_, l)| LightU { pos_radius: l.pos.extend(l.radius).to_array(), color: lin(l.color).extend(0.0).to_array() })
        .collect()
}

/// Sunlight tints whites too much when taken literally: keep the brightness and part of the hue.
fn soften(sun: Vec3) -> Vec3 { sun.lerp(Vec3::splat(sun.max_element()), 0.55) }

pub fn globals(f: &Frame, size: (u32, u32), cascades: &[Cascade; CASCADES], s: &Settings) -> Globals {
    let aspect = size.0 as f32 / size.1.max(1) as f32;
    let view_proj = crate::game::view_proj(&f.camera, aspect);
    let env = &f.env;
    let lights = pick_lights(f);
    let mut all = [LightU::default(); MAX_LIGHTS];
    all[..lights.len()].copy_from_slice(&lights);
    let (w, h) = (size.0 as f32, size.1 as f32);
    let half_fov = (f.camera.fov_y * 0.5).tan();
    let thinnest_line = if s.samples == 1 { 1.1 * 2.0 * half_fov / h } else { 0.0 };
    let far = &cascades[CASCADES - 1];
    Globals {
        view_proj: view_proj.to_cols_array_2d(),
        inv_view_proj: view_proj.inverse().to_cols_array_2d(),
        view: glam::camera::rh::view::look_at_mat4(f.camera.eye, f.camera.target, Vec3::Y).to_cols_array_2d(),
        cascades: [0, 1].map(|i| cascades[i].view_proj.to_cols_array_2d()),
        eye: f.camera.eye.extend(f.time).to_array(),
        player: f.player_pos.extend(env.indoor.clamp(0.0, 1.0)).to_array(),
        sun_dir: to_sun(env).extend(0.0).to_array(),
        sun_color: soften(lin(env.sun_color)).extend(0.0).to_array(),
        ambient: lin(env.ambient).extend(0.0).to_array(),
        sky_top: lin(env.sky_top).extend(0.0).to_array(),
        sky_horizon: lin(env.sky_horizon).extend(0.0).to_array(),
        fog: lin(env.fog_color).extend(env.fog_density.max(0.0)).to_array(),
        screen: [w, h, 1.0 / w, 1.0 / h],
        shadow: [1.0 / s.shadow_size as f32, cascades[0].texel, cascades[1].texel, far.radius],
        shadow_center: far.center.extend(lights.len() as f32).to_array(),
        misc: [half_fov / 0.45f32.tan(), s.sea_steps as f32, thinnest_line, 0.0],
        lights: all,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frustum_keeps_what_is_in_front() {
        let c = Camera { eye: Vec3::ZERO, target: Vec3::Z, ..Default::default() };
        let fr = Frustum::new(&crate::game::view_proj(&c, 1.5));
        let at = |x, z| fr.contains(&Sphere { center: vec3(x, 0.0, z), radius: 1.0 });
        assert!(at(0.0, 10.0) && !at(0.0, -5.0) && !at(40.0, 10.0) && !at(0.0, 700.0));
    }

    #[test]
    fn player_is_inside_every_cascade() {
        let f = Frame { player_pos: vec3(13.0, 40.0, -7.0), ..Default::default() };
        for c in cascades(&f, 2048) {
            let p = c.view_proj.project_point3(f.player_pos);
            assert!(p.x.abs() < 1.0 && p.y.abs() < 1.0 && (0.0..1.0).contains(&p.z), "{p}");
        }
    }
}
