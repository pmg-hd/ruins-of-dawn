//! What is rubbed: strings under a bow or a wheel, metal and glass.
use super::{
    Note,
    graph::{band, chain, env, gain, high, low, mix, mul, noise, peak, puff},
    tone::{self, ALL, Body, Expression, Partial, Pressure, cents, drift, fade, resonance, ring, rise, sum},
};
use std::f32::consts::TAU;
use tono_core::{
    catalog,
    dsl::{Adsr, Curve, Modulator, Node, NoiseColor, Shape, Value},
};

/// Air, the two strong modes of the box and the hill of the bridge, as measured on violins; above it little is left.
const FIDDLE: Body = Body {
    peaks: &[(278.0, 0.9, 9.0), (415.0, 0.5, 11.0), (452.0, 1.1, 12.0), (552.0, 1.15, 11.0), (870.0, 0.7, 6.0), (1_250.0, 0.7, 4.0), (2_450.0, 1.1, 1.8)],
    floor: 0.36,
    rough: 4.5,
    seed: 83,
};
const GURDY: Body =
    Body { peaks: &[(240.0, 0.7, 5.0), (430.0, 0.8, 5.0), (960.0, 1.0, 3.5), (1_850.0, 0.8, 3.0), (3_300.0, 0.45, 2.5)], floor: 0.30, rough: 3.5, seed: 89 };

impl Note {
    /// One player's intonation: vibrato for most, a slow wander for the others.
    pub fn intonation(&mut self, width: f32, spread: f32) -> Value {
        let f = self.hz * cents(if self.player == 0 { 0.0 } else { spread * self.luck.either() });
        if self.player % 3 == 2 {
            let (from, to) = (f * cents(-width * 0.6), f * cents(width * 0.6));
            return Modulator::Rand { from, to, rate: 3.0 + 2.0 * self.luck.unit(), seed: self.luck.next() >> 40 }.into();
        }
        let rate = 4.8 + 1.3 * self.luck.unit();
        Modulator::Lfo { shape: Shape::Sine, rate, depth: f * (cents(width * (0.7 + 0.5 * self.luck.unit())) - 1.0), center: f }.into()
    }

    /// Resonances of the wooden box: violins above, cellos and basses below middle C.
    pub fn box_of_wood(&self) -> [Node; 4] {
        let s = if self.key >= 58 { 1.0 } else { 0.5 };
        [high((self.hz * 0.7).min(170.0), 0.7), peak(285.0 * s, 1.3, 2.5), peak(490.0 * s, 1.6, 2.0), peak(2_300.0 * s.sqrt(), 0.9, 2.0)]
    }

    pub fn strings(&mut self) -> Node {
        let v = self.vel;
        let bow = if self.player == 0 { self.catalogue(catalog::Strings::warm(), 1.0) } else { Node::Sawtooth { freq: self.intonation(11.0, 7.0) } };
        let edge = 1_300.0 + 4_300.0 * v + 0.9 * self.hz;
        let attack = (0.20 - 0.10 * v).min(self.held * 0.45).max(0.03);
        let opening = Adsr { a: attack * 2.2, d: 0.8, s: 0.8, r: 0.4, punch: 0.0 };
        let [a, b, c, d] = self.box_of_wood();
        let tone = chain([bow, a, b, c, d, low(Modulator::EnvMod { adsr: opening, from: edge * 0.45, to: edge }, 0.55), gain(0.26)]);
        let hair = chain([noise(NoiseColor::Pink), band(2_600.0, 0.6), gain(0.014 + 0.016 * v)]);
        // Long notes grow towards their middle, as a phrase would.
        let swell = Adsr { a: self.held * 0.45, d: self.held * 0.5, s: 0.4, r: 0.1, punch: 0.0 };
        let from = if self.held > 0.9 { 0.72 } else { 0.95 };
        mul([chain([mix([tone, hair]), gain(Modulator::EnvMod { adsr: swell, from, to: 1.0 })]), env(attack, 0.0, 1.0, 0.45), env(attack * 0.5, 0.0, 1.0, 0.6)])
    }

    pub fn spiccato(&mut self) -> Node {
        let v = self.vel;
        let bow = Node::Sawtooth { freq: (self.hz * cents(7.0 * self.luck.either())).into() };
        let [a, b, c, d] = self.box_of_wood();
        let bite = Modulator::Slide { from: 1_500.0 + 4_800.0 * v, to: 700.0 + 1_400.0 * v, secs: 0.12, curve: Curve::Exp };
        let tone = chain([bow, a, b, c, d, low(bite, 0.7), gain(0.42)]);
        let hair = puff(2_900.0, 0.8, 0.05, 0.12 * v);
        mul([mix([tone, hair]), env(0.007, 0.16, 0.16, 0.11), env(0.004, 0.0, 1.0, 0.11)])
    }

    pub fn tremolo(&mut self) -> Node {
        let bow = Node::Sawtooth { freq: self.intonation(9.0, 9.0) };
        let shake = Node::Tremolo { rate: 10.5 + 2.6 * self.luck.unit(), depth: 0.72 };
        let hair = chain([noise(NoiseColor::Pink), band(3_400.0, 0.7), gain(0.05)]);
        let edge = 1_600.0 + 2_600.0 * self.vel + 0.8 * self.hz;
        let tone = chain([mix([chain([bow, gain(0.24)]), hair]), high(self.hz * 0.8, 0.7), peak(2_300.0, 0.9, 2.0), low(edge, 0.6), shake]);
        let a = (self.held * 0.4).min(0.9);
        mul([tone, env(a, 0.0, 1.0, 0.5), env(a * 0.5, 0.0, 1.0, 0.5)])
    }

    // ---------- Alone ----------

    /// Folk fiddle, one player close by: hair on the string, slides into the notes, and a vibrato that wanders over the resonances of the box so
    /// that every partial flickers in its own way. Strings under the fingerboard ring along.
    pub fn fiddle(&mut self) -> Vec<f32> {
        let (f0, v, held) = (self.hz, self.vel, self.held);
        let scoop = if v > 0.4 { -(25.0 + 45.0 * v) * self.luck.unit() } else { -8.0 };
        let long = rise(held - 0.35, 0.5);
        let e = Expression { drift: 4.0, sigh: 0.0, ..self.expression(scoop, 0.085, 5.6, 17.0 * long, 0.24) };
        let attack = (0.095 - 0.06 * v).min(held * 0.4);
        let p = Pressure { attack, bite: 0.35 * v, swell: 0.24, flutter: 0.09, sway: 0.05, held, release: self.stop().min(0.16), seed: self.luck.next() };
        let bow = 0.10 + 0.02 * self.luck.either();
        let tone = self.blow(ALL, &e, &p, |n, hz, p| {
            let contact = (n * std::f32::consts::PI * bow).sin().abs() + 0.35;
            let box_starts = (hz / 260.0).min(1.0);
            0.30 * contact * box_starts * n.powf(-0.92) * FIDDLE.gain(hz) * (-hz / (1_700.0 + 4_300.0 * p.max(0.0) * v)).exp()
        });
        // The hair slips once per period; that is where the noise sits.
        let hair = tone::hiss(self.secs, &mut self.luck);
        let hair = sum([tone::band(&hair, 0.7, |_| 2_500.0), tone::band(&hair, 2.0, |_| 900.0)]);
        let scratch = 0.05 * (0.4 + v);
        let hair = tone::shape(hair, |t| {
            let slip = 0.35 + 0.65 * (1.0 - (f0 * t).fract()).powi(2);
            p.at(t, 0.0).max(0.0) * slip * (0.016 + 0.010 * v + scratch * fade(t, 0.14))
        });
        let under = [1.0, 2.0, 3.0].map(|n| Partial { hz: f0 * n, level: 0.016 / n, secs: 1.6, bloom: 0.12 });
        let under = ring(self.secs, &under, |_| 0.0, (9.0, 1.0));
        sum([tone, hair, under])
    }

    /// Two strings on a turning wheel: a drone that never breathes in. It leans with the hand that turns, and from about 0.7 on the jerk of the
    /// wrist makes the loose bridge buzz at the start of the note.
    pub fn hurdy_gurdy(&mut self) -> Vec<f32> {
        let (f0, v, held) = (self.hz, self.vel, self.held);
        let (turn, phase) = (1.7 + 0.5 * self.luck.unit(), self.luck.unit());
        let wheel = move |t: f32| (TAU * (turn * t + phase)).sin();
        let p = Pressure { attack: 0.045, bite: 0.0, swell: 0.0, flutter: 0.05, sway: 0.0, held, release: self.stop(), seed: self.luck.next() };
        let seed = self.luck.next();
        let string = |tune: f32, level: f32, phase: u64| {
            let strength = move |t: f32, n: f32, hz: f32| {
                let lean = 1.0 + 0.07 * wheel(t) + 0.08 * drift(seed ^ phase ^ n as u64, t * 5.0);
                level * p.at(t, 0.0) * lean * n.powf(-0.55) * GURDY.gain(hz) * (-hz / (1_900.0 + 2_600.0 * v)).exp()
            };
            tone::harmonics(self.secs, ALL, seed ^ phase, move |t| f0 * cents(tune + 2.0 * wheel(t) + 2.5 * drift(seed ^ phase, t * 3.0)), strength)
        };
        let strings = sum([string(1.3, 0.12, 100), string(-1.9, 0.10, 200)]);
        let jerk = 0.11 * (v - 0.66).max(0.0);
        let buzz = |t: f32| rise(t, 0.012) * (1.0 - rise(t - 0.06, 0.12));
        let buzz = tone::harmonics(
            self.secs.min(0.25),
            ALL,
            seed,
            |_| f0,
            |t, n, hz| {
                jerk * buzz(t)
                    * n.powf(-0.15)
                    * (resonance(hz, 2_100.0, 1.6) + 0.8 * resonance(hz, 3_600.0, 2.0))
                    * (0.7 + 0.3 * drift(seed ^ 7 ^ n as u64, t * 60.0))
            },
        );
        let hiss = tone::hiss(self.secs, &mut self.luck);
        let hiss = tone::shape(tone::band(&hiss, 0.8, |_| 2_200.0), |t| 0.016 * p.at(t, 0.0) * (1.0 + 0.3 * wheel(t)));
        // Wooden keys knock on the melody strings; a drone has none.
        let key = if self.key >= 60 { 0.05 } else { 0.0 };
        let key = tone::click(self.secs, &mut self.luck, 1_100.0, 1.2, 0.018, key);
        sum([strings, buzz, hiss, key])
    }

    /// Edge of a thick steel plate under a bow. It takes a while to speak; then its modes come and go and beat against each other.
    pub fn bowed_metal(&mut self) -> Vec<f32> {
        let (f0, v, held) = (self.hz, self.vel, self.held);
        let slow = (held * 0.45).min(0.55);
        let (seed, release) = (self.luck.next(), self.stop());
        let even = (220.0 / f0).powf(0.35);
        let modes = [
            (1.0, 0.30, 0.7),
            (1.002_5, 0.14, 0.9),
            (2.0, 0.05, 1.0),
            (2.744, 0.10 * (0.4 + v), 1.15),
            (2.751, 0.06, 1.3),
            (5.36, 0.045 * v, 1.5),
            (8.72, 0.016 * v, 1.7),
        ];
        let voices = modes.into_iter().enumerate().map(|(i, (ratio, level, late))| {
            let seed = seed ^ (i as u64 * 977);
            let strength = move |t: f32, _, _| {
                let stick = 1.0 + if i == 0 { 0.10 } else { 0.55 } * drift(seed, t * 3.1);
                even * level * stick * rise(t, slow * late).powf(1.3) * (1.0 - rise(t - held, release)).powi(2)
            };
            tone::harmonics(self.secs, 1, seed, move |t| f0 * ratio * cents(-9.0 * (1.0 - rise(t, slow)) + 1.5 * drift(seed ^ 1, t)), strength)
        });
        let metal = sum(voices.collect::<Vec<_>>());
        let rub = tone::hiss(self.secs, &mut self.luck);
        let rub = sum([tone::band(&rub, 9.0, |_| f0 * 2.744), tone::band(&rub, 0.8, |_| 2_400.0)]);
        let rub = tone::shape(rub, |t| (0.018 + 0.014 * v) * rise(t, slow * 0.5) * (1.0 - rise(t - held, 0.12)) * (1.0 + 0.5 * drift(seed ^ 9, t * 11.0)));
        sum([metal, rub])
    }

    /// Wet finger on the rim of a turning glass: nearly a sine, out of nothing and back. The two halves of the rim pass under the finger.
    pub fn glass(&mut self) -> Vec<f32> {
        let (f0, v, held) = (self.hz, self.vel, self.held);
        let attack = (held * 0.42).min(0.34 - 0.14 * v).max(0.03);
        let e = Expression { drift: 2.0, ..self.expression(-9.0, attack * 1.2, 1.0, 0.0, 9.0) };
        let p = Pressure { attack, bite: 0.0, swell: 0.25, flutter: 0.05, sway: 0.0, held, release: self.stop(), seed: self.luck.next() };
        let (turn, phase) = (2.7 + 0.5 * self.luck.unit(), self.luck.unit());
        let rim = move |t: f32| 1.0 + 0.11 * (TAU * (turn * t + phase)).sin();
        let tone =
            self.blow(4, &e, &p, |n, _, p| 0.40 * (600.0 / f0).powf(0.25) * [1.0, 0.045, 0.022, 0.006][n as usize - 1] * if n > 1.0 { p * (0.4 + v) } else { 1.0 });
        let skin = tone::hiss(self.secs, &mut self.luck);
        let skin = sum([tone::band(&skin, 14.0, |_| f0), tone::shape(tone::band(&skin, 1.5, |_| (f0 * 2.3).min(4_000.0)), |_| 0.25)]);
        let skin = tone::shape(skin, |t| 0.045 * p.at(t, 0.0) * (1.0 - rise(t - held, 0.2)));
        sum([tone::shape(tone, rim), skin])
    }
}
