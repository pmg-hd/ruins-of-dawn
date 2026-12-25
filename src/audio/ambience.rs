//! The bed under everything: wind and birds outdoors, a low rumble and drips inside the temple.
use super::{bank::Bank, dsp::*, sfx::Cue, shots::Shots};
use crate::types::vec3;

const BLOCK_SECS: f32 = BLOCK as f32 / RATE;

pub struct Ambience {
    /// 0 = outdoors, 1 = inside.
    pub inside: f32,
    time: f32,
    next_cue: f32,
    rng: Rng,
    wind: [Svf; 2],
    whistle: [Svf; 2],
    rumble: [OnePole; 2],
    level: Frame2,
}

impl Ambience {
    pub fn new() -> Self {
        Self {
            inside: 0.0,
            time: 0.0,
            next_cue: 2.5,
            rng: Rng::new(77),
            wind: Default::default(),
            whistle: Default::default(),
            rumble: Default::default(),
            level: [0.0; 2],
        }
    }

    pub fn run(&mut self, indoors: bool, bank: &Bank, shots: &mut Shots, out: &mut Block) {
        self.inside += (indoors as u8 as f32 - self.inside) * block_rate(0.8);
        self.time = (self.time + BLOCK_SECS) % 36_000.0;
        self.breathe(out);
        self.next_cue -= BLOCK_SECS;
        if self.next_cue < 0.0 {
            self.creature(indoors, bank, shots);
        }
    }

    /// Wind whose gusts come from slow, unrelated oscillations.
    fn breathe(&mut self, out: &mut Block) {
        let slow = |hz: f32, phase: f32| (std::f32::consts::TAU * (self.time * hz + phase).fract()).sin();
        let gust = 0.5 + 0.22 * slow(0.071, 0.0) + 0.16 * slow(0.113, 0.4) + 0.12 * slow(0.271, 0.7);
        let drift = slow(0.047, 0.2);
        for c in 0..2 {
            let side = if c == 0 { -1.0 } else { 1.0 };
            self.wind[c].tune(230.0 + 330.0 * gust + 40.0 * side * drift, 0.8);
            self.whistle[c].tune(1_050.0 + 700.0 * gust + 90.0 * side * drift, 3.5);
        }
        let goal = [(1.0 - self.inside) * (0.35 + gust), self.inside * (0.8 + 0.3 * slow(0.09, 0.1))];
        let from = self.level;
        self.level = goal;
        let low = OnePole::coef(58.0);
        for (i, o) in out.iter_mut().enumerate() {
            let k = i as f32 / BLOCK as f32;
            let outdoors = from[0] + (goal[0] - from[0]) * k;
            let indoors = from[1] + (goal[1] - from[1]) * k;
            let shared = self.rng.signed();
            for c in 0..2 {
                let n = shared * 0.4 + self.rng.signed() * 0.75;
                let wind = self.wind[c].run(n).1 * 0.048 + self.whistle[c].run(n).1 * 0.0065 * gust;
                o[c] += wind * outdoors + self.rumble[c].low(n, low) * 0.13 * indoors;
            }
        }
    }

    fn creature(&mut self, indoors: bool, bank: &Bank, shots: &mut Shots) {
        let around = vec3(self.rng.signed(), 0.3 * self.rng.unit(), self.rng.signed()).normalize_or(vec3(1.0, 0.0, 0.0));
        let (cue, wait, distance) =
            if indoors { (Cue::Drip, (1.4, 6.0), (6.0, 40.0)) } else { (Cue::Bird, (1.8, 7.5), (14.0, 55.0)) };
        let at = shots.ears.pos + around * self.rng.range(distance.0, distance.1);
        shots.play(bank, cue, at);
        self.next_cue = self.rng.range(wait.0, wait.1);
    }
}
