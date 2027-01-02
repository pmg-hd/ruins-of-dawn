//! CPU mirrors of the WGSL uniform structs, plus the colour convention.
//!
//! Every colour handed to the renderer (`Environment`, `Material`, tints, lights, particles, UI) is a display-referred
//! sRGB value, the way a colour picker shows it. Channels above 1 keep their hue and scale the linear intensity.
use super::{light::MAX_ROOMS, movers::MAX_MOVERS};
use crate::types::*;
use bytemuck::{Pod, Zeroable};

/// Lamps of the place, and lights that come and go, which never take the room of a lamp.
pub const MAX_LAMPS: usize = 40;
pub const MAX_FLASHES: usize = 8;
pub const MAX_LIGHTS: usize = MAX_LAMPS + MAX_FLASHES;
pub const MAX_JOINTS: usize = 256;
pub const CASCADES: usize = 2;

type M4 = [[f32; 4]; 4];

/// `Globals` in `common.wgsl`. All colours are linear.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Globals {
    pub view_proj: M4,
    pub inv_view_proj: M4,
    pub view: M4,
    pub cascades: [M4; CASCADES],
    /// xyz = camera position, w = time in seconds.
    pub eye: [f32; 4],
    /// xyz = player position, w = 0 outdoors .. 1 indoors.
    pub player: [f32; 4],
    /// xyz = direction towards the sun.
    pub sun_dir: [f32; 4],
    pub sun_color: [f32; 4],
    pub ambient: [f32; 4],
    pub sky_top: [f32; 4],
    pub sky_horizon: [f32; 4],
    /// w = density per metre.
    pub fog: [f32; 4],
    /// Width, height and their inverses, in render pixels.
    pub screen: [f32; 4],
    pub water: [f32; 4],
    pub water_bounds: [f32; 4],
    pub wake: [f32; 4],
    /// x = 1 / cascade size, yz = metres per texel of each cascade, w = radius covered by the far cascade.
    pub shadow: [f32; 4],
    /// xyz = centre of the far cascade, w = number of point lights.
    pub shadow_center: [f32; 4],
    /// x = outline scale for the current field of view, y = unused,
    /// z = thinnest outline at 1 m, in metres, w = number of movers.
    pub misc: [f32; 4],
    /// xyz = metres per second, w = strength of the rainbow.
    pub wind: [f32; 4],
    /// Clouds, rain, snow and water on the ground, each 0..1.
    pub weather: [f32; 4],
    /// Flashlight: xyz = where it is, w = reach.
    pub torch: [f32; 4],
    /// xyz = where it points, w = cosine at the edge of the cone.
    pub torch_dir: [f32; 4],
    /// Black while it is off.
    pub torch_color: [f32; 4],
    pub lights: [LightU; MAX_LIGHTS],
    /// Corner of each room and the depth where it takes over; cells per metre. Without any room the first one has no cells.
    pub rooms: [[[f32; 4]; 2]; MAX_ROOMS],
    /// Rounded boxes around what moves: centre with the radius in w, and half the size of the core.
    pub movers: [[[f32; 4]; 2]; MAX_MOVERS],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub struct LightU {
    pub pos_radius: [f32; 4],
    pub color: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct MaterialU {
    pub color: [f32; 4],
    /// w = alpha cutoff.
    pub shade: [f32; 4],
    pub emissive: [f32; 4],
    /// w = outline width in metres at 1 m.
    pub outline: [f32; 4],
}

/// Thicker outlines, in metres at 1 m, stop looking like ink.
const MAX_OUTLINE: f32 = 0.0035;

impl MaterialU {
    pub fn new(m: &Material) -> Self {
        Self {
            color: lin(m.color.truncate()).extend(m.color.w).to_array(),
            shade: lin(m.shade).extend(0.5).to_array(),
            emissive: lin(m.emissive).extend(0.0).to_array(),
            outline: lin(m.outline_color).extend(m.outline.min(MAX_OUTLINE)).to_array(),
        }
    }
}

/// One skinned draw. Joints are the three rows of each affine matrix: 256 of them fit the 16 KB uniform limit.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct SkinU {
    /// Where the sun stands as seen from the face: x = 1 when to the left, y = turn away from the front (0..1 is 0..180 degrees),
    /// z = height (0..1 is 0..90 degrees), limited to `scene::FRINGE_REACH`. w = damage flash.
    pub face_sun: [f32; 4],
    /// Centre of the head in world space; w = 1 when the mesh has a face.
    pub head: [f32; 4],
    pub joints: [[[f32; 4]; 3]; MAX_JOINTS],
    pub wet: Moisture,
    pub atlas: [f32; 4],
}

/// Per-instance vertex data of static meshes.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct Instance {
    pub rows: [[f32; 4]; 3],
    pub tint: [f32; 4],
    /// x = flash, y = dissolve, z = random phase, w = 1 if it can move.
    pub fx: [f32; 4],
}

/// Per-instance vertex data of particles.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct ParticleU {
    /// w = size.
    pub pos: [f32; 4],
    /// w = rotation.
    pub stretch: [f32; 4],
    pub color: [f32; 4],
    /// x = sprite kind, y = 1 when additive.
    pub kind: [f32; 4],
}

/// `Post` in `post.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct PostU {
    pub inv_view_proj: M4,
    /// xyz = camera, w = time.
    pub eye: [f32; 4],
    /// xyz = feet of the player.
    pub player: [f32; 4],
    /// hurt, slowmo, fade, bloom strength.
    pub fx: [f32; 4],
    /// x = 1 when the target needs manual sRGB encoding, y = shaft strength, z = indoor, w = 1 for edge smoothing.
    pub flags: [f32; 4],
    /// Contours of the world, see `ink::uniform`.
    pub ink: [f32; 4],
    pub lens: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct UiU {
    /// Virtual pixels to clip space; z = 1 when the target needs manual sRGB encoding.
    pub scale: [f32; 4],
}

/// sRGB to linear, see the module docs.
pub fn lin(c: Vec3) -> Vec3 {
    let peak = c.max_element().max(1.0);
    (c / peak).max(Vec3::ZERO).map(srgb_to_linear) * peak
}

pub fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

pub fn linear_to_srgb(c: f32) -> f32 {
    if c <= 0.0031308 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }
}

/// The three rows of an affine matrix.
pub fn rows(m: &Mat4) -> [[f32; 4]; 3] {
    let t = m.transpose();
    [t.x_axis.to_array(), t.y_axis.to_array(), t.z_axis.to_array()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_keep_hue_above_one() {
        let c = lin(vec3(3.0, 1.5, 0.0));
        assert!((c.x - 3.0).abs() < 1e-5 && c.z == 0.0);
        assert!((c.y - 3.0 * srgb_to_linear(0.5)).abs() < 1e-4);
        assert!((linear_to_srgb(srgb_to_linear(0.37)) - 0.37).abs() < 1e-5);
    }

    #[test]
    fn uniforms_fit_downlevel_limits() {
        let limit = wgpu::Limits::downlevel_defaults().max_uniform_buffer_binding_size as usize;
        assert!(size_of::<SkinU>() <= limit && size_of::<Globals>() <= limit);
    }
}
