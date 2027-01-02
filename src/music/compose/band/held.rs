//! What sounds as long as there is air: voices, pipes, free reeds and the synthetic bed.
use super::{
    Note,
    graph::{chain, env, gain, low, mix, mul, noise, peak},
    tone::{self, ALL, Body, Expression, Pressure, fade, resonance, rise, sum},
};
use tono_core::dsl::{Modulator, Node, NoiseColor};

/// Box, grille and the metal plates of the reeds.
const SQUEEZE: Body = Body { peaks: &[(420.0, 0.6, 3.0), (980.0, 0.8, 3.0), (1_900.0, 0.7, 2.5), (3_400.0, 0.35, 2.0)], floor: 0.42, rough: 3.0, seed: 97 };

impl Note {
    /// Women above middle C, men below. Dark vowel when soft, open when loud.
    pub fn choir(&mut self) -> Node {
        let v = self.vel;
        let open = ((v - 0.3) * 2.0).clamp(0.0, 1.0);
        let vowel = |oo: f32, ah: f32| oo + (ah - oo) * open;
        let s = if self.key >= 57 { 1.0 } else { 0.84 };
        let f1 = (vowel(400.0, 790.0) * s).max(self.hz * 1.04);
        let throat = [
            Node::Highshelf { cutoff: 700.0.into(), gain_db: -9.0 },
            peak(f1, 2.6, 11.0),
            peak((vowel(860.0, 1_220.0) * s).max(f1 * 1.35), 4.0, 10.0),
            peak(2_850.0 * s, 5.0, 11.0),
            peak(3_700.0 * s, 5.0, 7.0),
            low(5_600.0, 0.6),
        ];
        let folds = Node::Sawtooth { freq: self.intonation(17.0, 9.0) };
        let breath = chain([noise(NoiseColor::Pink), gain(0.11)]);
        let voice = chain([mix([folds, breath])].into_iter().chain(throat).chain([gain(0.085)]));
        let a = (self.held * 0.35).min(0.42);
        mul([voice, env(a, 0.0, 1.0, 0.8), env(a * 0.6, 0.0, 1.0, 0.8)])
    }

    /// Warm bed: slowly drifting saws far below their edge, over a sine.
    pub fn pad(&mut self) -> Node {
        let f = self.hz;
        let saws = |f: f32, detune_cents| Node::Super { wave: Default::default(), freq: f.into(), voices: 5, detune_cents };
        let cutoff = Modulator::Rand { from: 420.0 + 0.5 * f, to: 850.0 + 0.9 * f, rate: 0.7, seed: self.key as u64 };
        let body = chain([mix([chain([saws(f, 9.0), gain(0.5)]), chain([saws(f * 2.0, 6.0), gain(0.10)])]), low(cutoff, 0.6), low(2_600.0, 0.6)]);
        let round = chain([Node::Sine { freq: f.into() }, gain(0.12)]);
        let a = (self.held * 0.4).min(1.1);
        mul([mix([body, round]), env(a, 0.0, 1.0, 1.5), env(a * 0.5, 0.0, 1.0, 1.5)])
    }

    /// One row of pipes: `ratio` of the written pitch, tuned `tune` cents off.
    fn rank(&mut self, ratio: f32, tune: f32, count: usize, p: &Pressure, level: impl Fn(f32, f32) -> f32) -> Vec<f32> {
        let written = self.hz;
        self.hz *= ratio * tone::cents(tune);
        let e = Expression { drift: 1.5, ..self.expression(-10.0, 0.05, 1.0, 0.0, 9.0) };
        let row = self.blow(count, &e, p, |n, hz, _| level(n, hz));
        self.hz = written;
        row
    }

    /// Small church organ: a stopped and an open flute, an octave, a soft fifth over it. From 0.6 on a row of reeds joins with the full chest.
    pub fn organ(&mut self) -> Vec<f32> {
        let (v, held, release) = (self.vel, self.held, self.stop() * 0.9);
        let p = |attack: f32, seed| Pressure { attack: attack.min(held * 0.5), bite: 0.0, swell: 0.0, flutter: 0.025, sway: 0.0, held, release, seed };
        let seeds = [(); 4].map(|_| self.luck.next());
        let rows = [p(0.085, seeds[0]), p(0.065, seeds[1]), p(0.06, seeds[2]), p(0.10, seeds[3])];
        // Long pipes are louder to the microphone than to the ear.
        let weight = (self.hz / 130.0).clamp(0.3, 1.0).powf(0.3);
        let stopped = self.rank(1.0, 0.0, 9, &rows[0], |n, _| 0.20 * weight * if n % 2.0 == 1.0 { n.powf(-1.5) } else { 0.04 });
        let open = self.rank(1.0, 2.2, 12, &rows[1], |n, hz| 0.11 * weight * n.powf(-0.9) * (-hz / 3_500.0).exp());
        let octave = self.rank(2.0, -1.4, 10, &rows[2], |n, hz| 0.085 * n.powf(-1.1) * (-hz / 3_500.0).exp());
        let fifth = self.rank(3.0, 1.0, 4, &rows[2], |n, hz| 0.030 * n.powf(-1.6) * (-hz / 4_000.0).exp());
        let full = 0.16 * rise(v - 0.55, 0.35);
        let reeds = self.rank(1.0, -3.0, ALL, &rows[3], |n, hz| full * n.powf(-0.35) * (0.35 + resonance(hz, 750.0, 1.3)) / (1.0 + (hz / 2_400.0).powi(2)));
        let wind = tone::hiss(self.secs, &mut self.luck);
        let chiff = (self.hz * 4.0).clamp(700.0, 3_500.0);
        let wind = tone::shape(tone::band(&wind, 0.9, |_| chiff), |t| (0.005 + 0.035 * rise(t, 0.01) * fade(t, 0.11)) * (1.0 - rise(t - held, 0.1)));
        sum([stopped, open, octave, fifth, reeds, wind])
    }

    /// Accordion with two reeds per note that beat against each other. The bellows push into the note; buttons click at both ends.
    pub fn squeeze_box(&mut self) -> Vec<f32> {
        let (v, held, written) = (self.vel, self.held, self.hz);
        let apart = 5.0 + 1.5 * self.luck.unit();
        let p = Pressure {
            attack: (0.050 - 0.025 * v).min(held * 0.5),
            bite: 0.25 * v,
            swell: 0.30,
            flutter: 0.05,
            sway: 0.0,
            held,
            release: self.stop(),
            seed: self.luck.next(),
        };
        let reed = |note: &mut Self, tune: f32, level: f32| {
            note.hz = written * tone::cents(tune);
            let e = Expression { drift: 1.5, sigh: -12.0, ..note.expression(-14.0 * v, 0.05, 1.0, 0.0, 9.0) };
            note.blow(ALL, &e, &p, |n, hz, p| level * n.powf(-0.40) * SQUEEZE.gain(hz) * (-hz / (650.0 + 3_500.0 * p.max(0.0) * (0.08 + v))).exp())
        };
        let reeds = [reed(self, apart, 0.13), reed(self, -apart, 0.09)];
        self.hz = written;
        let air = tone::hiss(self.secs, &mut self.luck);
        let air = tone::shape(tone::band(&air, 0.6, |_| 1_700.0), |t| 0.008 * p.at(t, 0.0).max(0.0));
        let down = tone::click(self.secs, &mut self.luck, 1_500.0, 1.4, 0.016, 0.035);
        let up = tone::click(self.stop(), &mut self.luck, 1_100.0, 1.4, 0.016, 0.022);
        let mut out = sum(reeds.into_iter().chain([air, down]));
        tone::place(&mut out, held, &up);
        out
    }
}
