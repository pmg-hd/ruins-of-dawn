//! What the weather of a place does to somebody who stands in it: sun and shade, rain, wind, water and fires.
//! Level design makes use of it by placing roofs, pools and braziers. What she makes of it is up to her clothes, see `player::comfort`.
use super::{World, physics::Physics, weather};
use crate::{chapter::Chapter, types::*};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Exposure {
    /// -1 bitter cold, 0 pleasant, 1 scorching.
    pub warmth: f32,
    /// 0..1: how much of her is in a pool or under falling water.
    pub water: f32,
    /// 0..1: rain that reaches her.
    pub rain: f32,
    /// Metres per second around her.
    pub wind: f32,
    /// 0..1: how close a fire is.
    pub fire: f32,
}

/// Direct light on her, looked at a few times per second and blended, so that the shadow of a pole does not flicker.
#[derive(Default)]
pub(super) struct Sunlit {
    share: f32,
    lit: bool,
    turn: u32,
}

/// A brazier warms up to this many metres, more if it is big.
const HEARTH: f32 = 4.5;
/// The shadow of anything further away than this is not felt.
const SHADE: f32 = 70.0;

impl World {
    pub(super) fn feel(&mut self, dt: f32, feet: Vec3, ph: &Physics) {
        // The memory that teaches the moves and her own garden leave her in peace.
        if matches!(self.level.chapter, Chapter::Prologue | Chapter::Home) {
            return;
        }
        let chest = feet + Vec3::Y * 1.15;
        let (air, sun) = weather::warmth(self.level.chapter);
        if self.sunlit.turn % 10 == 0 {
            let to = -self.env.sun_dir.normalize_or(Vec3::NEG_Y);
            self.sunlit.lit = self.env.indoor < 0.5 && ph.ray(chest + to * 0.5, to, SHADE).is_none();
        }
        self.sunlit.turn = self.sunlit.turn.wrapping_add(1);
        self.sunlit.share += (f32::from(u8::from(self.sunlit.lit)) - self.sunlit.share) * (1.0 - (-dt * 3.0).exp());

        let sky = self.weather.air.sky;
        let fire = self.level.fires.iter().map(|f| 1.0 - (f.pos.distance(chest) - 0.9).max(0.0) / (HEARTH * f.size.clamp(0.5, 1.5))).fold(0.0, f32::max);
        let rain = if self.weather.under { 0.0 } else { sky.rain };
        let snow = if self.weather.under { 0.0 } else { sky.snow };
        // Walls take the edge off whatever the air is like out there.
        let inside = 1.0 - 0.45 * self.env.indoor.max(if self.weather.under { 0.5 } else { 0.0 });
        let warmth = air * inside + sun * self.sunlit.share * (1.0 - 0.8 * sky.cloud) - 0.12 * rain - 0.16 * snow;
        let wind = self.weather.air.wind.length().max(self.wind.length());
        self.exposure = Exposure {
            warmth: (warmth + 0.95 * fire).clamp(-1.0, 1.0),
            water: self.water.contact(chest, &self.state, &self.level.waterfalls)
                .max(0.35 * self.water.contact(feet + Vec3::Y * 0.35, &self.state, &self.level.waterfalls)),
            rain,
            wind,
            fire,
        };
    }
}
