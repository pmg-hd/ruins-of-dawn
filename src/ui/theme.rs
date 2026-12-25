//! Palette and easing curves. Colours are sRGB with straight alpha.
use crate::types::*;

const fn rgb(hex: u32) -> Vec4 {
    let [_, r, g, b] = hex.to_be_bytes();
    Vec4::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0)
}

/// Panels.
pub const NIGHT: Vec4 = rgb(0x18_21_3A);
/// Backdrops and text shadows.
pub const ABYSS: Vec4 = rgb(0x0A_0F_20);
/// Main text.
pub const IVORY: Vec4 = rgb(0xF6_F2_E8);
/// Secondary text.
pub const MIST: Vec4 = rgb(0xB4_BF_D6);
/// Ornaments and selection.
pub const GOLD: Vec4 = rgb(0xE6_C9_8C);
pub const GOLD_BRIGHT: Vec4 = rgb(0xFF_EE_C4);
pub const GOLD_DEEP: Vec4 = rgb(0x9C_7D_48);
/// Aether: focus and energy.
pub const AETHER: Vec4 = rgb(0x6C_E4_E6);
pub const HEALTH: Vec4 = rgb(0x9B_E8_A6);
pub const WARNING: Vec4 = rgb(0xF7_B9_5C);
pub const DANGER: Vec4 = rgb(0xF2_68_6B);
pub const GEM: Vec4 = rgb(0x7F_C8_FF);

pub fn mix(a: Vec4, b: Vec4, t: f32) -> Vec4 {
    a.lerp(b, t.clamp(0.0, 1.0))
}
/// Green when healthy, amber when hurt, red when in danger.
pub fn health_color(hp: f32) -> Vec4 {
    if hp > 0.5 {
        mix(WARNING, HEALTH, (hp - 0.5) * 4.0)
    } else {
        mix(DANGER, WARNING, (hp - 0.25) * 4.0)
    }
}

/// 0..1 progress of something that starts at `delay` and lasts `length` seconds.
pub fn ramp(t: f32, delay: f32, length: f32) -> f32 {
    ((t - delay) / length).clamp(0.0, 1.0)
}
pub fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}
pub fn ease_in_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// Overshoots a little before settling.
pub fn ease_back(t: f32) -> f32 {
    let u = t.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.4 * u * u * u + 1.4 * u * u
}
/// Frame-rate independent approach: `rate` is roughly the inverse of the time constant.
pub fn approach(value: &mut f32, goal: f32, rate: f32, dt: f32) {
    *value += (goal - *value) * (1.0 - (-rate * dt).exp());
}
