//! The bed under everything: recorded loops for each place, moved by synthesised gusts, plus birds outdoors and drips inside.
use super::{
    bank::Bank,
    dsp::*,
    sample::{Playhead, Sample},
    sfx::{Cue, Mix},
    shots::{Shots, hear},
};
use crate::types::{Vec3, vec3};

/// Recorded loops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bed {
    Wind,
    Forest,
    Temple,
    Water,
    Fire,
}
pub const BEDS: [Bed; 5] = [Bed::Wind, Bed::Forest, Bed::Temple, Bed::Water, Bed::Fire];

/// What surrounds the listener.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Surroundings {
    pub indoors: bool,
    /// The closest water and fire.
    pub water: Option<Vec3>,
    pub fire: Option<Vec3>,
}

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
    loops: [Loop; BEDS.len()],
    /// 0..1: how far the recordings have taken over from the synthesised wind.
    recorded: f32,
}

#[derive(Clone, Copy, Default)]
struct Loop {
    head: Playhead,
    gain: Frame2,
}
impl Loop {
    /// Adds the loop to `out`, gliding towards `goal`.
    fn run(&mut self, sample: &Sample, goal: Frame2, out: &mut Block) {
        let from = self.gain;
        for (g, goal) in self.gain.iter_mut().zip(goal) {
            *g += (goal - *g) * block_rate(0.35);
        }
        if from[0].max(from[1]).max(self.gain[0]).max(self.gain[1]) < 1e-4 {
            return;
        }
        let mut x = SILENCE;
        sample.read(&mut self.head, 1.0, &mut x);
        for (i, (o, x)) in out.iter_mut().zip(x).enumerate() {
            let k = i as f32 / BLOCK as f32;
            for c in 0..2 {
                o[c] += x[c] * (from[c] + (self.gain[c] - from[c]) * k);
            }
        }
    }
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
            loops: Default::default(),
            recorded: 0.0,
        }
    }

    pub fn run(&mut self, around: &Surroundings, bank: &Bank, shots: &mut Shots, out: &mut Block) {
        let indoors = around.indoors;
        self.inside += (indoors as u8 as f32 - self.inside) * block_rate(0.8);
        self.time = (self.time + BLOCK_SECS) % 36_000.0;
        let gust = self.breathe(out);
        self.play_loops(around, gust, bank, shots, out);
        self.next_cue -= BLOCK_SECS;
        if self.next_cue < 0.0 {
            self.creature(indoors, bank, shots);
        }
    }

    fn play_loops(&mut self, around: &Surroundings, gust: f32, bank: &Bank, shots: &Shots, out: &mut Block) {
        let ready = BEDS.iter().all(|&b| bank.bed(b).is_some());
        self.recorded += (ready as u8 as f32 - self.recorded) * block_rate(1.0);
        let outside = 1.0 - self.inside;
        let from = |at: Option<Vec3>, gain: f32, reach: f32| {
            let mix = Mix { gain, reach: Some(reach), reverb: 0.0, duck: 0.0, wander: 0.0, variants: 1 };
            at.map_or([0.0; 2], |at| hear(&mix, at, &shots.ears).gain)
        };
        for (bed, l) in BEDS.into_iter().zip(&mut self.loops) {
            let Some(sample) = bank.bed(bed) else { continue };
            let goal = match bed {
                Bed::Wind => [0.065 * outside * (0.4 + 1.2 * gust); 2],
                Bed::Forest => [0.07 * outside; 2],
                Bed::Temple => [0.07 * self.inside; 2],
                Bed::Water => from(around.water, 0.16 * (1.0 - 0.7 * self.inside), 12.0),
                Bed::Fire => from(around.fire, 0.17, 5.0),
            };
            l.run(sample, goal.map(|g| g * self.recorded), out);
        }
    }

    /// Wind whose gusts come from slow, unrelated oscillations. Returns their strength, 0..1.
    fn breathe(&mut self, out: &mut Block) -> f32 {
        let slow = |hz: f32, phase: f32| (std::f32::consts::TAU * (self.time * hz + phase).fract()).sin();
        let gust = 0.5 + 0.22 * slow(0.071, 0.0) + 0.16 * slow(0.113, 0.4) + 0.12 * slow(0.271, 0.7);
        let drift = slow(0.047, 0.2);
        for c in 0..2 {
            let side = if c == 0 { -1.0 } else { 1.0 };
            self.wind[c].tune(230.0 + 330.0 * gust + 40.0 * side * drift, 0.8);
            self.whistle[c].tune(1_050.0 + 700.0 * gust + 90.0 * side * drift, 3.5);
        }
        let own = 1.0 - 0.7 * self.recorded;
        let goal = [(1.0 - self.inside) * (0.35 + gust) * own, self.inside * (0.8 + 0.3 * slow(0.09, 0.1)) * own];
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
        gust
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
