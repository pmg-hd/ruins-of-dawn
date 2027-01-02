//! Camera frustum and sun shadow cascades.
use super::{Settings, light::{MAX_INNER, MAX_ROOMS}, movers::MAX_MOVERS, store::Sphere, uniforms::*};
use crate::{types::*, world::level::sky};
use glam::camera::rh::{proj::directx::{orthographic, perspective}, view::{look_at_mat4, look_to_mat4}};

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

#[derive(Clone, Copy)]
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

/// Metres over which a lamp comes on and goes out at the end of the list, and how far from her the light of one is still worth showing.
const DAWN: f32 = 5.0;
const LAST_LAMP: f32 = 60.0;

/// The `most` lamps nearest to her or to the camera, and with them the lights that come and go. A lamp that is about to lose its place has
/// gone dark before, and nothing but her own way decides about that: a shot in the same room must not put one out.
fn pick_lights(f: &Frame, most: usize, flashes: usize) -> Vec<LightU> {
    let nearest = |all: &[PointLight]| {
        let mut v: Vec<(f32, PointLight)> = all
            .iter()
            .filter(|l| l.radius > 0.0)
            .map(|l| (l.pos.distance(f.player_pos).min(l.pos.distance(f.camera.eye)) - l.radius, *l))
            .collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v
    };
    let lamps = nearest(&f.lamps);
    // Metres from her to the first one that is left out.
    let end = lamps.get(most).map_or(LAST_LAMP, |l| l.0.min(LAST_LAMP));
    let lamps = lamps.into_iter().take(most).map(|(gap, l)| (l, ((end - gap) / DAWN).clamp(0.0, 1.0)));
    let flashes = nearest(&f.lights).into_iter().take(flashes).map(|(_, l)| (l, 1.0));
    lamps
        .chain(flashes)
        .filter(|(_, k)| *k > 0.0)
        .map(|(l, k)| LightU { pos_radius: l.pos.extend(l.radius).to_array(), color: (lin(l.color) * k).extend(0.0).to_array() })
        .collect()
}

/// What openings show from inside: the light of the nearest place outdoors. Looks back first and far, because the doorways of the temple
/// are in line: the day at its entrance shows from the abyss. The halls beyond get the dawn that waits ahead.
pub fn outside(env: &Environment, eye: Vec3) -> Environment {
    if env.indoor <= 0.0 {
        return *env;
    }
    let steps = |way: f32| (0..40).map(move |k| eye + Vec3::Z * (k as f32 * 4.0 * way));
    let open = steps(-1.0).chain(steps(1.0)).map(|p| sky::environment(env.chapter, p)).find(|e| e.indoor <= 0.0).unwrap_or_default();
    // Blended over the first steps past a threshold, where the light of the hall takes over.
    sky::blend(env, &open, (env.indoor * 8.0).min(1.0))
}

/// Camera matrix with depth reversed: 1 at the near plane, 0 at the far one. Floats are densest around zero, which makes up for the
/// coarse steps of perspective: surfaces a fraction of a millimetre apart stay apart anywhere in the level.
pub fn view_proj(c: &Camera, roll: f32, aspect: f32) -> Mat4 {
    perspective(c.fov_y, aspect, c.far, c.near) * view(c, roll)
}
/// World to camera. `roll` turns the camera clockwise, so the world appears to turn the other way.
fn view(c: &Camera, roll: f32) -> Mat4 {
    Mat4::from_rotation_z(roll) * look_at_mat4(c.eye, c.target, Vec3::Y)
}

/// Sunlight tints whites too much when taken literally: keep the brightness and part of the hue.
fn soften(sun: Vec3) -> Vec3 { sun.lerp(Vec3::splat(sun.max_element()), 0.55) }

pub fn globals(f: &Frame, size: (u32, u32), cascades: &[Cascade; CASCADES], s: &Settings) -> Globals {
    let aspect = size.0 as f32 / size.1.max(1) as f32;
    let view_proj = view_proj(&f.camera, f.roll, aspect);
    let lights = pick_lights(f, s.lamps.min(MAX_LAMPS), if s.simple { 3 } else { MAX_FLASHES });
    let mut all = [LightU::default(); MAX_LIGHTS];
    all[..lights.len()].copy_from_slice(&lights);
    let (w, h) = (size.0 as f32, size.1 as f32);
    let half_fov = (f.camera.fov_y * 0.5).tan();
    let thinnest_line = if s.samples == 1 { 1.1 * 2.0 * half_fov / h } else { 0.0 };
    let far = &cascades[CASCADES - 1];
    let globals = Globals {
        view_proj: view_proj.to_cols_array_2d(),
        inv_view_proj: view_proj.inverse().to_cols_array_2d(),
        view: view(&f.camera, f.roll).to_cols_array_2d(),
        cascades: [0, 1].map(|i| cascades[i].view_proj.to_cols_array_2d()),
        eye: f.camera.eye.extend(f.time).to_array(),
        player: f.player_pos.extend(0.0).to_array(),
        sun_dir: [0.0; 4],
        sun_color: [0.0, 0.0, 0.0, f.air.drift.x],
        ambient: [0.0, 0.0, 0.0, f.air.drift.y],
        sky_top: [0.0; 4],
        sky_horizon: [0.0; 4],
        fog: [0.0; 4],
        screen: [w, h, 1.0 / w, 1.0 / h],
        water: [f.immersion, f.swim_speed, f.waterline.map_or(-1e4, |w| w.0), f.waterline.map_or(-1e4, |w| w.1)],
        water_bounds: f.waterline.map_or([0.;4], |w| w.2.to_array()),
        wake: f.wake.to_array(),
        shadow: [1.0 / s.shadow_size as f32, cascades[0].texel, cascades[1].texel, far.radius],
        shadow_center: far.center.extend(lights.len() as f32).to_array(),
        misc: [half_fov / 0.45f32.tan(), s.water.min(super::Quality::High) as u8 as f32, thinnest_line, 0.0],
        wind: f.air.wind.extend(f.air.bow).to_array(),
        weather: [f.air.sky.cloud, f.air.sky.rain, f.air.sky.snow, f.air.wet],
        torch: f.torch.map_or([0.0; 4], |t| t.pos.extend(Torch::REACH).to_array()),
        torch_dir: f.torch.map_or([0.0; 4], |t| t.dir.extend(Torch::EDGE).to_array()),
        torch_color: f.torch.map_or([0.0; 4], |_| (lin(vec3(1.0, 0.93, 0.78)) * 2.6).extend(1.0).to_array()),
        lights: all,
        rooms: [[[0.0, 0.0, 0.0, f32::MAX], [0.0; 4]]; MAX_ROOMS],
        movers: [[[0.0; 4]; 2]; MAX_MOVERS],
    };
    globals.with(&f.env)
}

impl Globals {
    /// Adds what keeps light away: the solved rooms and the boxes around everything that moves.
    pub fn surround(&mut self, rooms: &[[[f32; 4]; 2]], movers: &[[[f32; 4]; 2]]) {
        self.rooms[..rooms.len()].copy_from_slice(rooms);
        // The closed ones once more at the very end, where the shader looks first.
        let inner = rooms.iter().filter(|r| r[1][3] < 0.0);
        self.rooms[MAX_ROOMS - MAX_INNER..].iter_mut().zip(inner).for_each(|(slot, r)| *slot = *r);
        self.movers[..movers.len()].copy_from_slice(movers);
        self.misc[3] = movers.len() as f32;
    }

    /// The same view under another light.
    pub fn with(self, env: &Environment) -> Self {
        let colour = |c: Vec3| lin(c).extend(0.0).to_array();
        let [x, y, z, _] = self.player;
        Self {
            player: [x, y, z, env.indoor.clamp(0.0, 1.0)],
            sun_dir: to_sun(env).extend(0.0).to_array(),
            sun_color: soften(lin(env.sun_color)).extend(self.sun_color[3]).to_array(),
            ambient: { let [r, g, b, _] = colour(env.ambient); [r, g, b, self.ambient[3]] },
            sky_top: colour(env.sky_top),
            sky_horizon: colour(env.sky_horizon),
            fog: lin(env.fog_color).extend(env.fog_density.max(0.0)).to_array(),
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frustum_keeps_what_is_in_front() {
        let c = Camera { eye: Vec3::ZERO, target: Vec3::Z, ..Default::default() };
        let fr = Frustum::new(&view_proj(&c, 0.0, 1.5));
        let at = |x, z| fr.contains(&Sphere { center: vec3(x, 0.0, z), radius: 1.0 });
        assert!(at(0.0, 10.0) && !at(0.0, -5.0) && !at(40.0, 10.0) && !at(0.0, 700.0));
    }

    #[test]
    fn depth_runs_from_one_to_zero() {
        let c = Camera { eye: Vec3::ZERO, target: Vec3::Z, ..Default::default() };
        let depth = |z: f32| view_proj(&c, 0.0, 1.5).project_point3(Vec3::Z * z).z;
        assert!((depth(c.near) - 1.0).abs() < 1e-4 && depth(c.far).abs() < 1e-6 && depth(5.0) > depth(6.0));
    }

    #[test]
    fn openings_show_the_sky_outside() {
        let at = |z: f32| outside(&sky::environment(Default::default(), Vec3::Z * z), Vec3::Z * z);
        let (day, dawn) = (sky::environment(Default::default(), Vec3::ZERO), sky::environment(Default::default(), Vec3::Z * 400.0));
        for (z, sky) in [(205.0, day), (240.0, day), (310.0, day), (353.0, day), (361.0, dawn), (376.0, dawn), (400.0, dawn), (428.0, dawn), (440.0, dawn)] {
            assert!(at(z).sky_top.distance(sky.sky_top) < 0.02 && at(z).sun_dir.distance(sky.sun_dir) < 0.05, "{z}");
        }
    }

    /// Brightness of each lamp that was chosen, by its place.
    fn shining(f: &Frame, most: usize) -> Vec<([f32; 4], f32)> {
        pick_lights(f, most, 8).iter().map(|l| (l.pos_radius, l.color[0])).collect()
    }

    #[test]
    fn no_lamp_goes_on_or_off_at_once() {
        // A long gallery with a lamp every three metres on each side.
        let lamp = |k: i32| PointLight { pos: vec3((k % 2 * 8 - 4) as f32, 3.0, (k / 2 * 3) as f32), color: Vec3::ONE, radius: 7.0 };
        for (count, most) in [(60, 5), (60, 8), (60, 20), (60, 40), (9, 40)] {
            let mut before: Option<Vec<([f32; 4], f32)>> = None;
            for step in 0..900 {
                let player_pos = Vec3::Z * step as f32 * 0.1;
                let camera = Camera { eye: player_pos + vec3((step as f32 * 0.1).sin() * 3.0, 2.0, -4.0), ..Default::default() };
                // She shoots now and then.
                let lights = if step % 7 == 0 { vec![PointLight { pos: player_pos + Vec3::ONE, color: Vec3::ONE, radius: 5.0 }; 3] } else { vec![] };
                let f = Frame { player_pos, camera, lamps: (0..count).map(lamp).collect(), lights, ..Default::default() };
                let now: Vec<_> = shining(&f, most).into_iter().filter(|(at, _)| at[3] == 7.0).collect();
                assert!(now.len() <= most);
                if let Some(before) = &before {
                    let was = |all: &[([f32; 4], f32)], at| all.iter().find(|l| l.0 == at).map_or(0.0, |l| l.1);
                    for (at, _) in now.iter().chain(before) {
                        let jump = (was(&now, *at) - was(before, *at)).abs();
                        assert!(jump < 0.17, "{most} lamps, step {step}: {jump}");
                    }
                }
                before = Some(now);
            }
        }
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
