//! Small things she can do in her rooms: lamps, taps, the fire and a record. They last for the visit.
use super::*;
use crate::world::level::home as estate;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Comfort {
    /// Places in `Visit::dark` and `Visit::taps`.
    Lamp(u8),
    Tap(u8),
    Fire,
    Record,
}

/// Where she stands for each of them.
pub const COMFORTS: [(Comfort, Vec3); 7] = [
    (Comfort::Lamp(0), estate::LAMP),
    (Comfort::Lamp(1), estate::BED_LAMP),
    (Comfort::Tap(0), estate::SINK_SIDE),
    (Comfort::Tap(1), estate::TUB_SIDE),
    (Comfort::Tap(2), estate::BASIN_SIDE),
    (Comfort::Fire, estate::HEARTH),
    (Comfort::Record, estate::RECORDS),
];
const REACH: f32 = 0.95;

impl Comfort {
    pub fn near(p: Vec3) -> Option<Self> {
        COMFORTS.into_iter().map(|(c, at)| (c, at.distance(p))).filter(|(_, d)| *d < REACH).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(c, _)| c)
    }
    pub fn prompt(self, v: &estate::Visit) -> &'static str {
        let (on, words) = match self {
            Self::Lamp(k) => (v.dark & (1 << k) == 0, ["home.lampon", "home.lampoff"]),
            Self::Tap(k) => (v.taps & (1 << k) != 0, ["home.tapon", "home.tapoff"]),
            Self::Fire => (!v.cold, ["home.fireon", "home.fireoff"]),
            Self::Record => (v.record, ["home.recordon", "home.recordoff"]),
        };
        words[on as usize]
    }
    pub fn switch(self, v: &mut estate::Visit, ev: &mut Vec<Event>) {
        let at = COMFORTS.iter().find(|(c, _)| *c == self).map_or(Vec3::ZERO, |(_, p)| *p) + Vec3::Y;
        let sound = match self {
            Self::Lamp(k) => {
                v.dark ^= 1 << k;
                Sfx::Tick
            }
            Self::Tap(k) => {
                v.taps ^= 1 << k;
                Sfx::Lever
            }
            Self::Fire => {
                v.cold = !v.cold;
                let hearth = estate::HEARTH + vec3(0., 0.35, 1.);
                ev.push(Event::Burst(if v.cold { Burst::Dust } else { Burst::Glint }, hearth, Vec3::Y));
                Sfx::Rustle
            }
            Self::Record => {
                v.record = !v.record;
                Sfx::Tick
            }
        };
        ev.push(Event::Sfx(sound, at));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{audio::Audio, render::Quality};

    /// She stands at each of them, presses once to use it and once more to leave it as it was.
    #[test]
    fn everything_in_her_rooms_can_be_used() {
        let gpu = Gpu::new(None, (320, 180)).expect("offscreen GPU");
        let mut r = Renderer::new(&gpu, Quality::Lowest);
        let mut g = Game::new(&gpu, &mut r, Chapter::Home);
        g.ui.screen = Screen::Play;
        let mut audio = Audio::new(None);
        let still = Input::default();
        let press = Input { interact: Btn { held: true, pressed: true, released: false }, ..Default::default() };
        let state = |g: &Game| (g.world.home.dark, g.world.home.taps, g.world.home.cold, g.world.home.record);
        for (what, at) in COMFORTS {
            g.player.respawn(at, 0.);
            for _ in 0..30 {
                g.update(STEP + 1e-6, &still, &mut audio);
            }
            assert!(g.player.pos.distance(at) < 0.4, "{what:?} is blocked: {at} became {}", g.player.pos);
            let (before, words) = (state(&g), g.player.prompt);
            assert!(words.is_some(), "no prompt at {what:?}");
            for turn in 0..2 {
                g.update(STEP + 1e-6, &press, &mut audio);
                for _ in 0..8 {
                    g.update(STEP + 1e-6, &still, &mut audio);
                }
                assert_eq!(state(&g) == before, turn == 1, "{what:?}");
                assert_eq!(g.player.prompt == words, turn == 1, "{what:?}");
            }
        }
    }
}
