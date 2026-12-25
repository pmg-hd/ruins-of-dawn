//! Recipes for the sound effects: small layered syntheses, each with a few variants.
use super::{dsp::*, sample::Sample, synth::*};
use crate::types::Sfx;

pub const ALL: [Sfx; 36] = [
    Sfx::StepGrass,
    Sfx::StepStone,
    Sfx::Jump,
    Sfx::Land,
    Sfx::HardLand,
    Sfx::LedgeGrab,
    Sfx::Climb,
    Sfx::Slip,
    Sfx::Dodge,
    Sfx::Shot,
    Sfx::ShotHit,
    Sfx::MeleeSwing,
    Sfx::MeleeHit,
    Sfx::Grapple,
    Sfx::GrappleRelease,
    Sfx::Hurt,
    Sfx::Death,
    Sfx::Heal,
    Sfx::EnemyAlert,
    Sfx::EnemyShot,
    Sfx::EnemyStep,
    Sfx::EnemyHit,
    Sfx::EnemyDie,
    Sfx::BossRoar,
    Sfx::BossSlam,
    Sfx::Lever,
    Sfx::PlateDown,
    Sfx::BlockPush,
    Sfx::DoorOpen,
    Sfx::Gem,
    Sfx::Relic,
    Sfx::Checkpoint,
    Sfx::UiMove,
    Sfx::UiAccept,
    Sfx::UiBack,
    Sfx::DialogueTick,
];

/// Everything the one-shot player can start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    Game(Sfx),
    Bird,
    Drip,
}
pub const CUES: usize = ALL.len() + 2;

/// How a cue sits in the mix.
#[derive(Clone, Copy, Debug)]
pub struct Mix {
    pub gain: f32,
    /// Distance in metres at which it starts to fade; `None` plays centred at full level.
    pub reach: Option<f32>,
    pub reverb: f32,
    /// 0..1: how far the music steps back.
    pub duck: f32,
    /// Random pitch variation in cents.
    pub wander: f32,
    pub variants: u32,
}

impl Cue {
    pub fn index(self) -> usize {
        match self {
            Cue::Game(s) => s as usize,
            Cue::Bird => ALL.len(),
            Cue::Drip => ALL.len() + 1,
        }
    }
    pub fn all() -> impl Iterator<Item = Cue> {
        ALL.into_iter().map(Cue::Game).chain([Cue::Bird, Cue::Drip])
    }

    pub fn mix(self) -> Mix {
        let world = |gain: f32, reach: f32| Mix { gain, reach: Some(reach), reverb: 1.0, duck: 0.0, wander: 60.0, variants: 3 };
        let screen = |gain: f32| Mix { gain, reach: None, reverb: 0.5, duck: 0.0, wander: 0.0, variants: 1 };
        let Cue::Game(s) = self else {
            return match self {
                Cue::Bird => Mix { reverb: 2.5, variants: 6, wander: 150.0, ..world(0.09, 30.0) },
                _ => Mix { reverb: 2.2, variants: 4, wander: 300.0, ..world(0.12, 30.0) },
            };
        };
        match s {
            Sfx::StepGrass => Mix { variants: 5, ..world(0.17, 6.0) },
            Sfx::StepStone => Mix { variants: 5, ..world(0.20, 6.0) },
            Sfx::Jump => world(0.30, 7.0),
            Sfx::Land => world(0.42, 7.0),
            Sfx::HardLand => Mix { duck: 0.35, ..world(0.80, 9.0) },
            Sfx::LedgeGrab => world(0.45, 7.0),
            Sfx::Climb => world(0.30, 6.0),
            Sfx::Slip => world(0.40, 7.0),
            Sfx::Dodge => world(0.42, 7.0),
            Sfx::Shot => Mix { variants: 4, wander: 45.0, ..world(0.62, 10.0) },
            Sfx::ShotHit => Mix { variants: 4, wander: 120.0, ..world(0.50, 12.0) },
            Sfx::MeleeSwing => world(0.40, 7.0),
            Sfx::MeleeHit => Mix { duck: 0.15, ..world(0.78, 9.0) },
            Sfx::Grapple => world(0.58, 10.0),
            Sfx::GrappleRelease => world(0.40, 8.0),
            Sfx::Hurt => Mix { duck: 0.35, ..world(0.68, 10.0) },
            Sfx::Death => Mix { duck: 0.7, variants: 1, wander: 0.0, ..screen(0.80) },
            Sfx::Heal => Mix { reverb: 0.8, ..screen(0.48) },
            Sfx::EnemyAlert => world(0.55, 14.0),
            Sfx::EnemyShot => world(0.52, 13.0),
            Sfx::EnemyStep => world(0.50, 14.0),
            Sfx::EnemyHit => world(0.52, 12.0),
            Sfx::EnemyDie => Mix { duck: 0.3, ..world(0.85, 15.0) },
            Sfx::BossRoar => Mix { duck: 0.65, variants: 2, ..world(0.90, 40.0) },
            Sfx::BossSlam => Mix { duck: 0.65, variants: 2, ..world(1.90, 35.0) },
            Sfx::Lever => world(0.55, 9.0),
            Sfx::PlateDown => world(0.62, 11.0),
            Sfx::BlockPush => world(0.52, 9.0),
            Sfx::DoorOpen => Mix { duck: 0.3, variants: 1, ..world(0.85, 20.0) },
            Sfx::Gem => Mix { reverb: 0.8, ..screen(0.40) },
            Sfx::Relic => Mix { duck: 0.55, reverb: 1.0, ..screen(0.80) },
            Sfx::Checkpoint => Mix { reverb: 0.9, ..screen(0.45) },
            Sfx::UiMove => screen(0.14),
            Sfx::UiAccept => screen(0.30),
            Sfx::UiBack => screen(0.28),
            Sfx::DialogueTick => Mix { wander: 80.0, variants: 3, reverb: 0.1, ..screen(0.07) },
        }
    }

    pub fn synthesise(self) -> Vec<Sample> {
        (0..self.mix().variants)
            .map(|v| {
                let mut c = Clip::new(self.index() as u32 * 101 + v * 7);
                match self {
                    Cue::Game(s) => c.game(s),
                    Cue::Bird => c.bird(v),
                    Cue::Drip => c.drip(),
                }
                c.finish()
            })
            .collect()
    }
}

/// A sound under construction. Times are in seconds from its start.
struct Clip {
    x: Vec<f32>,
    rng: Rng,
    /// Overall pitch of this variant.
    tune: f32,
}

impl Clip {
    fn new(seed: u32) -> Self {
        let mut rng = Rng::new(seed);
        let tune = cents(rng.signed() * 90.0);
        Self { x: vec![], rng, tune }
    }

    fn finish(mut self) -> Sample {
        // Trims the inaudible end, then fades what is left.
        let peak = self.x.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        let end = self.x.iter().rposition(|x| x.abs() > peak * 0.0015).map_or(0, |i| i + 1);
        self.x.truncate(end);
        let fade = (self.x.len() as f32 / RATE * 0.25).min(0.15);
        soften_ends(&mut self.x, 0.0005, fade);
        Sample::one_shot(&self.x, 1.0)
    }

    /// The buffer from `at` on, grown to hold `secs`.
    fn room(&mut self, at: f32, secs: f32) -> &mut [f32] {
        let (from, to) = ((at * RATE) as usize, ((at + secs) * RATE) as usize);
        if self.x.len() < to {
            self.x.resize(to, 0.0);
        }
        &mut self.x[from..to]
    }

    /// A little randomness around 1.
    fn vary(&mut self, amount: f32) -> f32 {
        1.0 + self.rng.signed() * amount
    }

    fn ring(&mut self, at: f32, hz: f32, amp: f32, t60: f32) {
        let hz = hz * self.tune;
        ring(self.room(at, t60 * 1.2), hz, amp, t60, 0.0);
    }
    fn rings(&mut self, at: f32, amp: f32, modes: &[(f32, f32, f32)]) {
        for &(hz, a, t60) in modes {
            let hz = hz * self.vary(0.03);
            self.ring(at, hz, a * amp, t60);
        }
    }
    fn knock(&mut self, at: f32, hz: f32, q: f32, amp: f32, t60: f32) {
        let (hz, seed) = (hz * self.tune, self.rng.bits());
        knock(self.room(at, t60 * 1.2), hz, q, amp, t60, seed);
    }
    fn thump(&mut self, at: f32, hz: f32, bend: f32, amp: f32, t60: f32) {
        let hz = hz * self.tune;
        membrane(self.room(at, t60 * 1.1), hz, bend, amp, t60);
    }

    /// Rushing air: a noise band that slides from one frequency to another under a bell-shaped envelope.
    /// `lean` < 1 peaks early, > 1 peaks late.
    fn air(&mut self, at: f32, secs: f32, from: f32, to: f32, q: f32, amp: f32, lean: f32) {
        let (from, to) = (from * self.tune, to * self.tune);
        let mut noise = NoiseBand::new(from, q, self.rng.bits());
        let out = self.room(at, secs);
        let n = out.len() as f32;
        for (i, o) in out.iter_mut().enumerate() {
            let t = i as f32 / n;
            if i % 32 == 0 {
                noise.tune(from * (to / from).powf(t));
            }
            let e = (t.powf(lean) * std::f32::consts::PI).sin().max(0.0);
            *o += noise.next() * e * e * amp;
        }
    }

    /// Energy tone gliding from `from` to `to` Hz; `fm` makes it harsher.
    fn zap(&mut self, at: f32, secs: f32, from: f32, to: f32, glide: f32, fm: f32, amp: f32) {
        let (from, to) = (from * self.tune, to * self.tune);
        let out = self.room(at, secs);
        let (mut p, mut m) = (0.0f32, 0.0f32);
        for (i, o) in out.iter_mut().enumerate() {
            let t = i as f32 / RATE;
            let hz = to + (from - to) * (-t / glide).exp();
            p = (p + hz / RATE).fract();
            m = (m + hz * 1.503 / RATE).fract();
            let e = (-4.6 * t / secs).exp() * (t / 0.0015).min(1.0);
            let depth = fm * (-t / (secs * 0.4)).exp();
            *o += (std::f32::consts::TAU * p + depth * (std::f32::consts::TAU * m).sin()).sin() * e * amp;
        }
    }

    /// `count` small stones between `at` and `at + secs`, thinning out with time.
    fn pebbles(&mut self, at: f32, secs: f32, count: usize, low: f32, high: f32, amp: f32) {
        for _ in 0..count {
            let when = at + secs * self.rng.unit().powf(1.7);
            let hz = low * (high / low).powf(self.rng.unit());
            let a = amp * self.rng.range(0.2, 1.0) * (1.0 - 0.6 * (when - at) / secs);
            let t60 = self.rng.range(0.03, 0.09) * (1_200.0 / hz).powf(0.4);
            self.ring(when, hz, a * 0.6, t60);
            self.ring(when, hz * 1.73, a * 0.35, t60 * 0.7);
            self.knock(when, hz * 1.4, 1.2, a, t60 * 0.6);
        }
    }

    /// Stone dragged over stone: rumble plus irregular sticking and slipping.
    fn grind(&mut self, at: f32, secs: f32, hz: f32, amp: f32) {
        let mut rng = Rng::new(self.rng.bits());
        let (mut body, mut grit) = (NoiseBand::new(hz, 1.3, rng.bits()), NoiseBand::new(hz * 7.0, 0.8, rng.bits()));
        let mut wobble = OnePole::default();
        let slow = OnePole::coef(14.0);
        let out = self.room(at, secs);
        let n = out.len() as f32;
        for (i, o) in out.iter_mut().enumerate() {
            let t = i as f32 / n;
            let edge = (t / 0.08).min(1.0) * ((1.0 - t) / 0.2).min(1.0);
            let stick = (0.35 + (wobble.low(rng.signed(), slow) * 26.0).abs()).min(1.4);
            *o += (body.next() * 0.75 + grit.next() * 0.28) * stick * edge * amp;
        }
        let grains = (secs * 34.0) as usize;
        for _ in 0..grains {
            let when = at + secs * self.rng.range(0.04, 0.9);
            let f = hz * self.rng.range(1.5, 7.0);
            let a = amp * self.rng.range(0.05, 0.28);
            self.ring(when, f, a, 0.05);
        }
    }

    /// Glassy magic note.
    fn chime(&mut self, at: f32, key: f32, amp: f32, t60: f32) {
        let hz = key_hz(key);
        for (ratio, a, life) in [(1.0, 1.0, 1.0), (2.001, 0.38, 0.7), (3.003, 0.16, 0.45), (4.21, 0.10, 0.25), (6.8, 0.05, 0.12)]
        {
            self.ring(at, hz * ratio, amp * a, t60 * life);
            self.ring(at, hz * ratio * 1.0021, amp * a * 0.4, t60 * life);
        }
        self.knock(at, 5_200.0, 0.8, amp * 0.10, 0.02);
    }

    /// Scattered high sparkles.
    fn sparkle(&mut self, at: f32, secs: f32, count: usize, amp: f32) {
        const SCALE: [f32; 6] = [86.0, 88.0, 90.0, 93.0, 95.0, 98.0];
        for i in 0..count {
            let when = at + secs * (i as f32 + self.rng.unit()) / count as f32;
            let key = SCALE[self.rng.bits() as usize % SCALE.len()] + 12.0 * (self.rng.unit() * 1.4).floor();
            let a = amp * self.rng.range(0.3, 1.0);
            self.ring(when, key_hz(key), a, 0.35);
        }
    }

    fn step_on_stone(&mut self, at: f32, amp: f32) {
        self.thump(at, 105.0, 0.6, amp * 0.55, 0.09);
        self.rings(at, amp * 0.30, &[(420.0, 1.0, 0.05), (960.0, 0.8, 0.035), (2_150.0, 0.5, 0.022)]);
        self.knock(at, 1_500.0, 0.6, amp * 0.55, 0.035);
        self.knock(at + 0.002, 4_200.0, 0.8, amp * 0.22, 0.025);
    }

    /// A blow landing: body, crack and air.
    fn punch(&mut self, at: f32, amp: f32) {
        self.thump(at, 82.0, 1.6, amp, 0.24);
        self.thump(at, 165.0, 0.9, amp * 0.5, 0.12);
        self.knock(at, 950.0, 0.6, amp * 0.95, 0.07);
        self.knock(at, 3_000.0, 0.7, amp * 0.6, 0.035);
    }

    fn boom(&mut self, at: f32, hz: f32, amp: f32, t60: f32) {
        self.thump(at, hz, 1.8, amp, t60);
        self.thump(at, hz * 1.63, 1.1, amp * 0.5, t60 * 0.55);
        self.knock(at, 160.0, 0.7, amp * 0.65, t60 * 0.45);
        self.knock(at, 700.0, 0.5, amp * 0.60, t60 * 0.18);
        self.knock(at, 2_800.0, 0.5, amp * 0.5, 0.07);
    }

    fn game(&mut self, s: Sfx) {
        match s {
            Sfx::StepGrass => {
                self.thump(0.0, 78.0, 0.5, 0.30, 0.08);
                let bright = self.rng.range(2_300.0, 3_400.0);
                self.air(0.0, 0.11, bright, bright * 0.7, 0.8, 0.55, 0.6);
                self.air(0.045, 0.12, bright * 1.6, bright * 1.1, 0.9, 0.38, 0.8);
                self.pebbles(0.0, 0.13, 9, 2_500.0, 6_500.0, 0.05);
            }
            Sfx::StepStone => {
                self.step_on_stone(0.0, 1.0);
                let toe = self.rng.range(0.045, 0.065);
                self.step_on_stone(toe, 0.38);
                self.pebbles(0.01, 0.10, 4, 2_200.0, 5_000.0, 0.05);
            }
            Sfx::Jump => {
                self.knock(0.0, 520.0, 0.6, 0.40, 0.06);
                self.thump(0.0, 120.0, 0.5, 0.35, 0.09);
                self.air(0.01, 0.30, 420.0, 1_500.0, 1.7, 0.60, 0.55);
                self.air(0.03, 0.16, 3_200.0, 4_800.0, 0.9, 0.18, 0.7);
            }
            Sfx::Land => {
                self.thump(0.0, 74.0, 1.0, 0.95, 0.17);
                self.knock(0.0, 600.0, 0.5, 0.65, 0.06);
                self.knock(0.03, 2_100.0, 0.6, 0.25, 0.05);
                self.air(0.02, 0.18, 1_500.0, 700.0, 0.7, 0.13, 0.5);
            }
            Sfx::HardLand => {
                self.boom(0.0, 48.0, 1.0, 0.65);
                self.knock(0.0, 1_100.0, 0.5, 0.8, 0.09);
                self.pebbles(0.03, 0.55, 26, 700.0, 3_800.0, 0.20);
                self.air(0.04, 0.5, 900.0, 260.0, 0.6, 0.16, 0.45);
            }
            Sfx::LedgeGrab => {
                self.knock(0.0, 780.0, 0.8, 0.85, 0.055);
                self.knock(0.028, 1_150.0, 0.8, 0.65, 0.05);
                self.thump(0.0, 138.0, 0.6, 0.55, 0.09);
                self.pebbles(0.02, 0.22, 10, 1_500.0, 4_500.0, 0.12);
                self.air(0.05, 0.16, 1_300.0, 900.0, 2.2, 0.22, 0.8);
            }
            Sfx::Climb => {
                self.air(0.0, 0.17, 750.0, 1_400.0, 1.0, 0.55, 0.7);
                self.knock(0.10, 850.0, 0.8, 0.45, 0.05);
                self.air(0.13, 0.20, 1_700.0, 950.0, 1.2, 0.42, 0.8);
                self.pebbles(0.08, 0.22, 7, 1_800.0, 4_500.0, 0.09);
            }
            Sfx::Slip => {
                self.air(0.0, 0.50, 2_600.0, 750.0, 0.9, 0.75, 0.5);
                self.grind(0.0, 0.34, 330.0, 0.32);
                self.pebbles(0.04, 0.70, 32, 900.0, 4_200.0, 0.22);
            }
            Sfx::Dodge => {
                self.air(0.0, 0.34, 380.0, 1_350.0, 2.2, 0.9, 0.55);
                self.air(0.04, 0.24, 2_400.0, 1_000.0, 1.5, 0.40, 0.6);
                self.zap(0.0, 0.30, 520.0, 1_250.0, 0.12, 0.0, 0.07);
                self.knock(0.0, 420.0, 0.6, 0.30, 0.05);
            }
            Sfx::Shot => {
                // Crack, falling energy tone, punch in the chest and a glassy tail.
                self.knock(0.0, 3_600.0, 0.5, 0.75, 0.03);
                self.zap(0.0, 0.20, 2_300.0, 260.0, 0.022, 2.2, 0.62);
                self.zap(0.002, 0.13, 1_150.0, 150.0, 0.03, 0.8, 0.45);
                self.thump(0.0, 92.0, 2.4, 0.85, 0.16);
                self.air(0.01, 0.26, 2_600.0, 700.0, 0.8, 0.17, 0.45);
                let key = 86.0 + (self.rng.bits() % 3) as f32 * 2.0;
                self.ring(0.012, key_hz(key), 0.07, 0.40);
                self.ring(0.012, key_hz(key + 7.0), 0.04, 0.30);
            }
            Sfx::ShotHit => {
                self.knock(0.0, 1_700.0, 0.6, 0.85, 0.05);
                self.thump(0.0, 190.0, 1.4, 0.45, 0.08);
                self.zap(0.0, 0.12, 3_000.0, 900.0, 0.03, 1.5, 0.28);
                self.rings(0.0, 0.20, &[(1_870.0, 1.0, 0.18), (3_140.0, 0.7, 0.13), (4_730.0, 0.4, 0.09)]);
                self.pebbles(0.01, 0.16, 8, 1_800.0, 5_000.0, 0.12);
            }
            Sfx::MeleeSwing => {
                self.air(0.0, 0.24, 600.0, 2_300.0, 2.8, 0.95, 0.9);
                self.air(0.05, 0.17, 1_900.0, 4_200.0, 1.6, 0.38, 0.9);
            }
            Sfx::MeleeHit => {
                self.punch(0.0, 0.9);
                self.rings(0.0, 0.16, &[(310.0, 1.0, 0.12), (540.0, 0.7, 0.09), (1_280.0, 0.4, 0.05)]);
                self.pebbles(0.02, 0.18, 9, 1_200.0, 4_000.0, 0.14);
            }
            Sfx::Grapple => {
                // Trigger, cable paying out, hook biting at the end.
                self.knock(0.0, 1_900.0, 0.9, 0.65, 0.03);
                self.thump(0.0, 150.0, 1.2, 0.5, 0.09);
                self.air(0.01, 0.36, 900.0, 4_200.0, 2.4, 0.60, 0.7);
                self.zap(0.01, 0.40, 380.0, 1_500.0, 0.22, 0.7, 0.16);
                for i in 0..13 {
                    self.knock(0.03 + i as f32 * 0.024, 3_000.0 + 110.0 * i as f32, 3.0, 0.20, 0.012);
                }
                self.rings(0.36, 0.38, &[(1_240.0, 1.0, 0.30), (2_310.0, 0.8, 0.24), (3_870.0, 0.5, 0.18), (640.0, 0.5, 0.16)]);
                self.knock(0.36, 2_400.0, 0.7, 0.55, 0.035);
            }
            Sfx::GrappleRelease => {
                self.knock(0.0, 2_300.0, 1.0, 0.70, 0.025);
                self.rings(0.0, 0.22, &[(1_480.0, 1.0, 0.13), (2_640.0, 0.7, 0.10)]);
                self.air(0.01, 0.24, 3_600.0, 900.0, 2.0, 0.60, 0.5);
                self.zap(0.0, 0.18, 1_200.0, 320.0, 0.06, 0.4, 0.14);
            }
            Sfx::Hurt => {
                self.punch(0.0, 0.85);
                self.zap(0.0, 0.34, 420.0, 130.0, 0.09, 1.6, 0.34);
                self.rings(0.01, 0.12, &[(233.0, 1.0, 0.40), (247.0, 1.0, 0.40)]);
                self.air(0.02, 0.30, 1_600.0, 400.0, 0.8, 0.14, 0.45);
            }
            Sfx::Death => {
                self.boom(0.0, 41.0, 0.85, 1.7);
                // The dawn motif falling apart: minor, downwards, each note later than the last.
                for (i, key) in [81.0, 77.0, 74.0, 68.0, 62.0].into_iter().enumerate() {
                    self.chime(0.10 + 0.26 * i as f32 + 0.05 * (i * i) as f32 * 0.5, key, 0.30, 1.6);
                }
                self.rings(0.05, 0.10, &[(146.8, 1.0, 2.2), (155.6, 0.8, 2.0), (220.0, 0.5, 1.6)]);
                self.air(0.0, 1.9, 1_400.0, 180.0, 0.7, 0.13, 0.4);
            }
            Sfx::Heal => {
                for (i, key) in [74.0, 78.0, 81.0, 86.0, 90.0].into_iter().enumerate() {
                    self.chime(0.085 * i as f32, key, 0.36 - 0.03 * i as f32, 1.0);
                }
                self.air(0.0, 0.95, 700.0, 3_600.0, 1.6, 0.16, 0.8);
                self.sparkle(0.25, 0.65, 9, 0.05);
            }
            Sfx::EnemyAlert => {
                // Two stone horns a tritone apart.
                self.growl(0.0, 0.17, 196.0, 196.0, 0.55);
                self.growl(0.17, 0.48, 277.2, 270.0, 0.75);
                self.rings(0.0, 0.18, &[(830.0, 1.0, 0.25), (1_390.0, 0.6, 0.18)]);
                self.rings(0.17, 0.24, &[(1_110.0, 1.0, 0.45), (1_930.0, 0.7, 0.32)]);
                self.knock(0.17, 1_300.0, 0.7, 0.30, 0.05);
            }
            Sfx::EnemyShot => {
                self.zap(0.0, 0.36, 900.0, 110.0, 0.06, 3.2, 0.62);
                self.zap(0.0, 0.30, 460.0, 70.0, 0.07, 1.4, 0.45);
                self.knock(0.0, 1_400.0, 0.5, 0.45, 0.05);
                self.air(0.01, 0.34, 1_700.0, 350.0, 0.9, 0.17, 0.5);
            }
            Sfx::EnemyStep => {
                self.thump(0.0, 62.0, 0.9, 0.7, 0.24);
                self.rings(0.0, 0.42, &[(170.0, 1.0, 0.13), (395.0, 0.7, 0.08), (730.0, 0.4, 0.05)]);
                self.knock(0.0, 520.0, 0.6, 0.55, 0.09);
                self.pebbles(0.02, 0.18, 9, 900.0, 2_800.0, 0.12);
            }
            Sfx::EnemyHit => {
                self.knock(0.0, 1_150.0, 0.6, 0.85, 0.06);
                self.thump(0.0, 125.0, 1.2, 0.6, 0.12);
                self.rings(0.0, 0.32, &[(610.0, 1.0, 0.12), (1_420.0, 0.7, 0.09), (2_480.0, 0.4, 0.06)]);
                self.zap(0.0, 0.16, 1_900.0, 480.0, 0.04, 2.0, 0.22);
                self.pebbles(0.01, 0.22, 11, 1_000.0, 3_800.0, 0.18);
            }
            Sfx::EnemyDie => {
                self.boom(0.0, 55.0, 0.85, 0.8);
                self.pebbles(0.0, 1.05, 60, 350.0, 3_000.0, 0.34);
                self.zap(0.0, 0.7, 240.0, 1_300.0, 0.5, 1.4, 0.13);
                self.air(0.12, 0.95, 500.0, 3_800.0, 1.4, 0.22, 1.1);
                self.sparkle(0.45, 0.75, 12, 0.06);
            }
            Sfx::BossRoar => {
                self.growl(0.0, 2.7, 62.0, 43.0, 1.0);
                self.growl(0.06, 2.4, 93.0, 61.0, 0.55);
                self.thump(0.0, 44.0, 0.6, 0.5, 1.8);
                self.rings(0.0, 0.10, &[(212.0, 1.0, 1.6), (337.0, 0.8, 1.3), (518.0, 0.5, 0.9)]);
                self.air(0.1, 2.3, 900.0, 420.0, 0.7, 0.10, 0.6);
                self.pebbles(0.5, 1.7, 26, 500.0, 2_400.0, 0.10);
            }
            Sfx::BossSlam => {
                self.boom(0.0, 36.0, 1.0, 1.5);
                self.boom(0.035, 61.0, 0.55, 0.6);
                self.knock(0.0, 1_700.0, 0.5, 0.9, 0.11);
                self.pebbles(0.04, 1.4, 62, 300.0, 3_000.0, 0.30);
                self.grind(0.10, 1.1, 130.0, 0.13);
                saturate(&mut self.x, 1.3);
            }
            Sfx::Lever => {
                for i in 0..4 {
                    let a = 0.35 + 0.08 * i as f32;
                    self.knock(0.075 * i as f32, 1_900.0, 1.6, a, 0.025);
                    self.rings(0.075 * i as f32, a * 0.4, &[(1_350.0, 1.0, 0.05), (2_480.0, 0.6, 0.035)]);
                }
                self.thump(0.34, 96.0, 0.8, 0.9, 0.18);
                self.rings(0.34, 0.45, &[(290.0, 1.0, 0.20), (640.0, 0.8, 0.14), (1_180.0, 0.5, 0.09)]);
                self.knock(0.34, 900.0, 0.6, 0.65, 0.06);
            }
            Sfx::PlateDown => {
                self.grind(0.0, 0.30, 190.0, 0.55);
                self.boom(0.27, 60.0, 0.75, 0.40);
                self.rings(0.27, 0.35, &[(255.0, 1.0, 0.25), (571.0, 0.6, 0.16)]);
                self.chime(0.33, 74.0, 0.13, 1.1);
                self.chime(0.33, 81.0, 0.10, 1.1);
            }
            Sfx::BlockPush => {
                self.grind(0.0, 0.85, 165.0, 0.85);
                self.thump(0.02, 52.0, 0.2, 0.35, 0.45);
            }
            Sfx::DoorOpen => {
                self.knock(0.0, 420.0, 0.7, 0.8, 0.12);
                self.thump(0.0, 66.0, 0.8, 0.8, 0.35);
                self.grind(0.10, 2.35, 120.0, 0.80);
                self.grind(0.15, 2.2, 300.0, 0.22);
                self.pebbles(0.3, 1.9, 26, 700.0, 3_000.0, 0.10);
                self.boom(2.45, 44.0, 0.9, 0.95);
            }
            Sfx::Gem => {
                self.chime(0.0, 86.0, 0.42, 0.7);
                self.chime(0.065, 93.0, 0.46, 0.9);
                self.sparkle(0.10, 0.25, 4, 0.05);
            }
            Sfx::Relic => {
                // The title motif over a swelling D major chord.
                for (at, key) in [(0.0, 74.0), (0.36, 76.0), (0.48, 78.0), (0.96, 81.0), (1.32, 86.0)] {
                    self.chime(at, key, 0.36, 2.0);
                }
                for key in [50.0, 57.0, 62.0, 66.0, 69.0] {
                    self.glow(0.0, 3.5, key, 0.10);
                }
                self.air(0.0, 1.5, 500.0, 5_000.0, 1.4, 0.16, 1.4);
                self.sparkle(0.9, 1.8, 22, 0.05);
                self.thump(1.32, 55.0, 0.4, 0.45, 0.9);
            }
            Sfx::Checkpoint => {
                for (at, key) in [(0.0, 74.0), (0.15, 76.0), (0.30, 78.0), (0.50, 81.0)] {
                    self.chime(at, key, 0.34, 1.3);
                }
                self.glow(0.0, 1.7, 62.0, 0.07);
                self.glow(0.0, 1.7, 69.0, 0.06);
            }
            Sfx::UiMove => {
                self.ring(0.0, 1_320.0, 0.5, 0.055);
                self.ring(0.0, 2_640.0, 0.18, 0.035);
                self.knock(0.0, 3_400.0, 1.0, 0.16, 0.012);
            }
            Sfx::UiAccept => {
                self.chime(0.0, 81.0, 0.40, 0.32);
                self.chime(0.07, 86.0, 0.46, 0.55);
            }
            Sfx::UiBack => {
                self.chime(0.0, 81.0, 0.40, 0.26);
                self.chime(0.07, 76.0, 0.40, 0.42);
            }
            Sfx::DialogueTick => {
                let key = 79.0 + (self.rng.bits() % 3) as f32 * 2.0;
                self.ring(0.0, key_hz(key), 0.5, 0.05);
                self.ring(0.0, key_hz(key) * 2.0, 0.12, 0.03);
            }
        }
    }

    /// Soft sustained tone that swells and fades.
    fn glow(&mut self, at: f32, secs: f32, key: f32, amp: f32) {
        let hz = key_hz(key) * self.tune;
        let out = self.room(at, secs);
        let n = out.len() as f32;
        let mut p = [0.0f32; 3];
        for (i, o) in out.iter_mut().enumerate() {
            let t = i as f32 / n;
            let e = (t.powf(0.6) * std::f32::consts::PI).sin().max(0.0);
            for (k, (p, detune)) in p.iter_mut().zip([0.997, 1.0, 1.0035]).enumerate() {
                *p = (*p + hz * detune * if k == 1 { 2.0 } else { 1.0 } / RATE).fract();
                *o += (*p * std::f32::consts::TAU).sin() * e * amp * if k == 1 { 0.35 } else { 1.0 };
            }
        }
    }

    /// Beastly voice: rough detuned saws through moving throat resonances.
    fn growl(&mut self, at: f32, secs: f32, from: f32, to: f32, amp: f32) {
        let mut rng = Rng::new(self.rng.bits());
        let tune = self.tune;
        let out = self.room(at, secs);
        let n = out.len() as f32;
        let mut phase = [0.0f32, 0.31, 0.67];
        let mut throat = [Svf::default(); 3];
        let (mut jitter, mut rough) = (OnePole::default(), OnePole::default());
        let (slow, fast) = (OnePole::coef(9.0), OnePole::coef(32.0));
        for (i, o) in out.iter_mut().enumerate() {
            let t = i as f32 / n;
            // Pitch rises into the cry, then sinks.
            let arch = 1.0 + 0.35 * (t * std::f32::consts::PI).sin();
            let hz = from * (to / from).powf(t) * arch * tune * (1.0 + 2.2 * jitter.low(rng.signed(), slow));
            if i % 32 == 0 {
                let open = (t * 1.25).min(1.0).powf(0.6) * (1.0 - 0.45 * t);
                for (f, (a, b)) in throat.iter_mut().zip([(260.0, 640.0), (720.0, 1_250.0), (2_100.0, 2_900.0)]) {
                    f.tune(a + (b - a) * open, 3.2);
                }
            }
            let mut source = rng.signed() * 0.16;
            for (p, detune) in phase.iter_mut().zip([1.0, 1.013, 0.502]) {
                *p = (*p + hz * detune / RATE).fract();
                source += (*p * 2.0 - 1.0) * 0.4;
            }
            source *= (0.75 + 11.0 * rough.low(rng.signed(), fast)).clamp(0.15, 1.5);
            let [a, b, c] = &mut throat;
            let voice = a.run(source).1 * 1.0 + b.run(source).1 * 0.75 + c.run(source).1 * 0.4 + source * 0.10;
            let e = (t / 0.06).min(1.0) * ((1.0 - t) / 0.45).min(1.0).powf(1.3);
            *o += (voice * 2.2).tanh() * e * amp * 0.8;
        }
    }

    /// Short song of one of six imaginary species.
    fn bird(&mut self, species: u32) {
        // (start, length, from Hz, to Hz)
        let song: &[(f32, f32, f32, f32)] = match species {
            0 => &[(0.0, 0.09, 3_900.0, 4_700.0), (0.14, 0.09, 4_700.0, 3_900.0), (0.28, 0.16, 4_100.0, 5_000.0)],
            1 => &[(0.0, 0.22, 2_700.0, 2_500.0), (0.30, 0.30, 2_250.0, 2_100.0)],
            2 => &[
                (0.0, 0.05, 5_200.0, 4_300.0),
                (0.09, 0.05, 5_200.0, 4_300.0),
                (0.18, 0.05, 5_200.0, 4_300.0),
                (0.27, 0.05, 5_300.0, 4_300.0),
                (0.36, 0.14, 5_600.0, 3_900.0),
            ],
            3 => &[(0.0, 0.12, 3_100.0, 3_600.0), (0.18, 0.10, 3_600.0, 4_300.0), (0.34, 0.24, 4_300.0, 3_200.0)],
            4 => &[(0.0, 0.40, 1_950.0, 2_350.0)],
            _ => &[
                (0.0, 0.07, 4_400.0, 5_100.0),
                (0.10, 0.07, 4_000.0, 4_700.0),
                (0.20, 0.07, 3_700.0, 4_300.0),
                (0.32, 0.20, 3_400.0, 3_900.0),
            ],
        };
        for &(at, secs, from, to) in song {
            let out = self.room(at, secs);
            let n = out.len() as f32;
            let (mut p, mut v) = (0.0f32, 0.0f32);
            for (i, o) in out.iter_mut().enumerate() {
                let t = i as f32 / n;
                v = (v + 27.0 / RATE).fract();
                let trill = 1.0 + 0.012 * (v * std::f32::consts::TAU).sin();
                p = (p + (from + (to - from) * t) * trill / RATE).fract();
                let e = (t * std::f32::consts::PI).sin().powf(0.8);
                let angle = p * std::f32::consts::TAU;
                *o += (angle.sin() + 0.08 * (2.0 * angle).sin()) * e * 0.5;
            }
        }
    }

    /// Drop into a still pool: a bubble whose pitch jumps up.
    fn drip(&mut self) {
        let base = self.rng.range(780.0, 1_500.0);
        self.zap(0.0, 0.10, base, base * 1.75, 0.035, 0.0, 0.7);
        self.ring(0.004, base * 2.6, 0.10, 0.05);
        if self.rng.unit() > 0.5 {
            self.zap(0.13, 0.07, base * 1.35, base * 2.2, 0.03, 0.0, 0.25);
        }
    }
}
