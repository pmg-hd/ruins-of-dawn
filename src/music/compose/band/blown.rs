//! Flutes, reeds and brass.
use super::{
    Note,
    graph::{band, chain, env, gain, high, low, mix, mul, noise, peak, puff},
    tone::{self, ALL, Body, Expression, Pressure, cents, drift, fade, partial, resonance, ring, rise, sum},
};
use tono_core::{
    catalog,
    dsl::{Adsr, Curve, Modulator, Node, NoiseColor},
};

/// Apricot wood and a wide double reed, close to a voice that hums.
const DUDUK: Body = Body { peaks: &[(480.0, 1.0, 2.0), (1_120.0, 0.85, 2.6), (2_650.0, 0.45, 3.0)], floor: 0.22, rough: 1.5, seed: 71 };
/// A metal cone in the bell lets through what is above it.
const MUTE: Body = Body { peaks: &[(430.0, 0.30, 1.5), (820.0, 0.5, 2.5), (1_450.0, 1.0, 1.8), (2_700.0, 0.6, 2.2)], floor: 0.16, rough: 2.0, seed: 73 };

/// Levels of the first harmonics, between those of low and of high notes.
fn blend<const N: usize>(n: f32, low: [f32; N], high: [f32; N], height: f32) -> f32 {
    let at = |levels: &[f32; N]| {
        let i = n as usize - 1;
        levels.get(i).copied().unwrap_or(levels[N - 1] * 0.6f32.powi((i + 1 - N) as i32))
    };
    let height = height.clamp(0.0, 1.0);
    at(&low) * (1.0 - height) + at(&high) * height
}

impl Note {
    /// Concert flute. The vibrato grows in after the attack; it is phase modulation below the audio range.
    pub fn flute(&mut self) -> Node {
        let (f, v) = (self.hz, self.vel);
        let rate = 5.0 + 0.3 * self.luck.unit();
        let depth = if self.held > 0.35 { f * (cents(15.0) - 1.0) / rate } else { 0.0 };
        let height = ((self.key as f32 - 62.0) / 30.0).clamp(0.0, 1.0);
        let partial = |n: f32, level: f32| {
            let scoop = Modulator::Slide { from: f * n * cents(-14.0), to: f * n, secs: 0.07, curve: Curve::Lin };
            let index = Modulator::Slide { from: 0.0, to: depth * n, secs: 0.55, curve: Curve::Exp };
            let shimmer = Node::Tremolo { rate, depth: if n > 1.0 { 0.3 } else { 0.1 } };
            chain([Node::Fm { freq: scoop.into(), ratio: rate / (f * n), index: index.into() }, shimmer, gain(level)])
        };
        let bright = 0.5 + 0.7 * v;
        let tone = mix([
            partial(1.0, 0.36),
            partial(2.0, 0.36 * bright * (0.40 - 0.24 * height)),
            partial(3.0, 0.36 * bright * (0.20 - 0.15 * height)),
            partial(4.0, 0.36 * bright * (0.07 - 0.05 * height)),
            partial(5.0, 0.36 * bright * (0.03 - 0.02 * height)),
        ]);
        let air = mix([
            chain([noise(NoiseColor::White), band((f * 2.0).min(3_800.0), 0.5), gain(0.02 + 0.03 * v)]),
            self.catalogue(catalog::Flute::concert(), 0.06),
        ]);
        let chiff = puff((f * 2.1).min(4_500.0), 1.6, 0.10, 0.05 * v);
        let a = 0.045 + 0.03 * (1.0 - v);
        mul([mix([tone, air, chiff]), env(a, 0.25, 0.86, 0.15), env(a * 0.5, 0.0, 1.0, 0.16)])
    }

    pub fn horn(&mut self) -> Node {
        let v = self.vel;
        let edge = 420.0 + 0.9 * self.hz + 2_500.0 * v * v;
        let lip = Adsr { a: 0.09, d: 0.35, s: 0.62, r: 0.25, punch: 0.0 };
        let cutoff = || Modulator::EnvMod { adsr: lip, from: edge * 0.4, to: edge };
        let buzz = Node::Sawtooth { freq: self.intonation(4.0, 5.0) };
        let bell = [high(80.0, 0.7), low(cutoff(), 0.6), low(cutoff(), 0.5), peak(430.0, 1.1, 3.5), peak(1_250.0, 1.4, 2.0), gain(0.34)];
        mul([chain([buzz].into_iter().chain(bell)), env(0.055, 0.3, 0.85, 0.28), env(0.03, 0.0, 1.0, 0.28)])
    }

    pub fn brass(&mut self) -> Node {
        let v = self.vel;
        let edge = 700.0 + 0.9 * self.hz + 4_300.0 * v * v;
        let lip = Adsr { a: 0.05, d: 0.25, s: 0.66, r: 0.2, punch: 0.0 };
        let cutoff = Modulator::EnvMod { adsr: lip, from: edge * 0.35, to: edge };
        let buzz = if self.player == 0 { self.catalogue(catalog::Brass::section(), 1.4) } else { Node::Sawtooth { freq: self.intonation(5.0, 6.0) } };
        let bell = [high(100.0, 0.7), low(cutoff, 0.8), peak(620.0, 0.9, 2.5), peak(1_500.0, 1.0, 3.0), low(5_200.0, 0.6), gain(0.26)];
        mul([chain([buzz].into_iter().chain(bell)), env(0.022, 0.2, 0.8, 0.2), env(0.012, 0.0, 1.0, 0.22)])
    }

    // ---------- One breath, one pitch ----------

    /// Harmonics that follow the breath: `level(n, hz, pressure)` is their level at some pressure.
    pub fn blow(&mut self, count: usize, e: &Expression, p: &Pressure, level: impl Fn(f32, f32, f32) -> f32) -> Vec<f32> {
        let (f0, seed) = (self.hz, self.luck.next());
        let strength = |t, n: f32, hz| {
            let now = p.at(t, e.sway(t));
            now * level(n, hz, now) * (1.0 + 0.09 * drift(seed ^ n as u64, t * 6.0))
        };
        tone::harmonics(self.secs, count, seed, |t| f0 * cents(e.cents(t)), strength)
    }

    /// Breath that does not turn into tone. Part of it stays free around `hz`, the rest is caught by the tube at the harmonics.
    fn breath(&mut self, e: &Expression, p: &Pressure, (hz, free): (f32, f32), caught: [f32; 4]) -> Vec<f32> {
        let air = tone::hiss(self.secs, &mut self.luck);
        let mut out = tone::shape(tone::low(&tone::band(&air, 0.45, |_| hz), 0.6, |_| 2.6 * hz), |_| free);
        for (i, level) in caught.into_iter().enumerate().filter(|c| c.1 > 0.0) {
            let n = i as f32 + 1.0;
            let tube = tone::band(&air, 11.0, |t| self.hz * n * cents(e.cents(t)));
            tone::place(&mut out, 0.0, &tone::shape(tube, |_| 4.0 * level));
        }
        // The air comes before the note and stays a little after it.
        let wide = Pressure { attack: p.attack * 0.5, bite: p.bite + 0.5, flutter: 0.25, ..*p };
        tone::shape(out, |t| wide.at(t, e.sway(t)).max(0.0).powf(0.8))
    }

    fn pressure(&mut self, attack: f32, bite: f32, swell: f32, sway: f32) -> Pressure {
        let attack = attack.min(self.held * 0.6).max(0.008);
        Pressure { attack, bite, swell, flutter: 0.05, sway, held: self.held, release: self.stop() * 0.95, seed: self.luck.next() }
    }

    /// End-blown reed flute: as much air as tone, the second harmonic above the first in the low register, a slide from below and a wide slow
    /// vibrato of the head.
    pub fn ney(&mut self) -> Vec<f32> {
        let v = self.vel;
        let height = (self.key as f32 - 62.0) / 13.0;
        let scoop = -(18.0 + 55.0 * v) * (1.0 + 0.3 * self.luck.either());
        let long = if self.held > 0.45 { 1.0 } else { 0.0 };
        let e = Expression { drift: 5.0, sigh: -35.0, ..self.expression(scoop, 0.11, 4.7, 21.0 * long, 0.30) };
        let p = self.pressure(0.085 - 0.03 * v, 0.1, 0.24, 0.16);
        let tone = self.blow(14, &e, &p, |n, _, p| {
            let dark = (-(1.0 - p.min(1.2)) * 0.35 * (n - 1.0)).exp();
            0.30 * dark * blend(n, [0.60, 0.95, 0.55, 0.36, 0.18, 0.14, 0.08, 0.05], [1.0, 0.44, 0.20, 0.09, 0.05, 0.025, 0.01, 0.005], height)
        });
        let air = self.breath(&e, &p, (1_700.0, 0.058 + 0.045 * v), [0.045, 0.05, 0.03, 0.018]);
        let lips = tone::click(self.secs, &mut self.luck, 1_500.0, 0.6, 0.06, 0.05 * v);
        sum([tone, air, lips])
    }

    /// Armenian kind of oboe with a wide reed: dark, nasal and close.
    pub fn duduk(&mut self) -> Vec<f32> {
        let v = self.vel;
        let scoop = -(12.0 + 40.0 * v) * (1.0 + 0.3 * self.luck.either());
        let long = if self.held > 0.5 { 1.0 } else { 0.0 };
        let e = Expression { drift: 3.0, sigh: -25.0, ..self.expression(scoop, 0.09, 5.3, 15.0 * long, 0.35) };
        let p = self.pressure(0.085 - 0.03 * v, 0.05, 0.22, 0.10);
        let tone = self.blow(ALL, &e, &p, |n, hz, p| {
            // A narrow cylinder prefers odd harmonics until the reed takes over.
            let even = if n % 2.0 == 0.0 { 0.42 + 0.58 * rise(hz - 600.0, 1_400.0) } else { 1.0 };
            0.21 * even * n.powf(-0.25) * DUDUK.gain(hz) * (-hz / (900.0 + 1_500.0 * p * (0.5 + v))).exp()
        });
        let air = self.breath(&e, &p, (1_300.0, 0.008 + 0.007 * v), [0.0, 0.006, 0.005, 0.0]);
        sum([tone, air])
    }

    /// Vessel flute of clay: next to no overtones, a halo of air, and a pitch that follows the breath up and down.
    pub fn ocarina(&mut self) -> Vec<f32> {
        let v = self.vel;
        let scoop = -(30.0 + 45.0 * v) * (1.0 + 0.3 * self.luck.either());
        let long = if self.held > 0.35 { 1.0 } else { 0.0 };
        let e = Expression { drift: 4.0, sigh: -70.0, ..self.expression(scoop, 0.06, 5.6, 14.0 * long, 0.22) };
        let p = self.pressure(0.045, 0.05, 0.2, 0.14);
        let tone = self.blow(5, &e, &p, |n, _, p| 0.42 * [1.0, 0.055, 0.045, 0.010, 0.006][n as usize - 1] * if n > 1.0 { p * (0.5 + v) } else { 1.0 });
        let air = self.breath(&e, &p, (1_700.0, 0.023 + 0.020 * v), [0.045, 0.0, 0.0, 0.0]);
        let chiff = tone::click(self.secs, &mut self.luck, (self.hz * 2.4).min(3_500.0), 1.0, 0.035, 0.09 * v);
        sum([tone, air, chiff])
    }

    /// Transverse flute of wood with open holes. The vibrato is more in the colour than in the pitch.
    pub fn wood_flute(&mut self) -> Vec<f32> {
        let v = self.vel;
        let height = (self.key as f32 - 64.0) / 18.0;
        let scoop = -(8.0 + 28.0 * v) * (1.0 + 0.4 * self.luck.either());
        let long = if self.held > 0.4 { 1.0 } else { 0.0 };
        let e = Expression { drift: 3.0, sigh: -18.0, ..self.expression(scoop, 0.06, 5.1, 12.0 * long, 0.28) };
        let p = self.pressure(0.055 - 0.015 * v, 0.1, 0.25, 0.10);
        let tone = self.blow(10, &e, &p, |n, _, p| {
            let colour = if n > 1.0 { (0.45 + 0.75 * v) * p.max(0.0) } else { 1.0 };
            0.36 * colour * blend(n, [0.85, 0.52, 0.34, 0.15, 0.09, 0.045, 0.02], [1.0, 0.20, 0.08, 0.03, 0.015, 0.007, 0.003], height)
        });
        let air = self.breath(&e, &p, (2_400.0, 0.017 + 0.016 * v), [0.015, 0.011, 0.006, 0.0]);
        let chiff = tone::click(self.secs, &mut self.luck, (self.hz * 2.1).min(4_000.0), 1.2, 0.05, 0.08 * v);
        sum([tone, air, chiff])
    }

    /// Recorder: a block guides the air, so the note is there at once, straight and a little innocent. It starts with its third harmonic.
    pub fn recorder(&mut self) -> Vec<f32> {
        let v = self.vel;
        let height = (self.key as f32 - 64.0) / 20.0;
        let long = if self.held > 0.8 { 1.0 } else { 0.0 };
        let e = Expression { drift: 2.5, sigh: -30.0, ..self.expression(-16.0, 0.035, 5.0, 5.0 * long, 0.5) };
        let p = self.pressure(0.026, 0.1, 0.10, 0.05);
        let seed = self.luck.unit();
        let tone = self.blow(9, &e, &p, |n, _, p| {
            let colour = if n > 1.0 { (0.5 + 0.6 * v) * p.max(0.0) } else { 1.0 };
            0.40 * colour * blend(n, [0.95, 0.13, 0.27, 0.05, 0.08, 0.02, 0.02], [1.0, 0.07, 0.10, 0.02, 0.02, 0.005, 0.005], height)
        });
        let third = (self.hz * 3.0).min(5_500.0);
        let chirp = ring(self.secs.min(0.12), &[partial(third * cents(-20.0 + 30.0 * seed), 0.05 + 0.05 * v, 0.07)], |_| 0.0, (9.0, 1.0));
        let air = self.breath(&e, &p, (3_400.0, 0.014 + 0.010 * v), [0.010, 0.0, 0.010, 0.0]);
        let chiff = tone::click(self.secs, &mut self.luck, 3_600.0, 0.8, 0.03, 0.06 * v);
        sum([tone, tone::shape(chirp, |t| rise(t, 0.006)), air, chiff])
    }

    /// Low register of a clarinet: a closed tube that leaves out the even harmonics as long as it can. Starts out of nothing.
    pub fn chalumeau(&mut self) -> Vec<f32> {
        let v = self.vel;
        let e = Expression { drift: 2.0, sigh: -8.0, ..self.expression(-7.0, 0.05, 4.8, if self.held > 1.2 { 4.0 } else { 0.0 }, 0.7) };
        let p = self.pressure(0.075 - 0.035 * v, 0.05, 0.25, 0.05);
        let lowest = (self.hz / 90.0).min(1.0).sqrt();
        let tone = self.blow(ALL, &e, &p, |n, hz, p| {
            let even = if n % 2.0 == 0.0 { 0.06 + 0.60 * rise(hz - 900.0, 1_300.0) } else { 1.0 };
            let throat = 1.0 + 0.7 * resonance(hz, 1_500.0, 2.0) - 0.35 * resonance(hz, 800.0, 2.0);
            0.34 * lowest * even * throat * n.powf(-0.62) * (-hz / (380.0 + 1_650.0 * p * (0.20 + v))).exp()
        });
        let air = self.breath(&e, &p, (1_800.0, 0.007 + 0.006 * v), [0.004, 0.0, 0.006, 0.0]);
        let key = ring(self.secs.min(0.06), &[partial(1_150.0, 0.010, 0.03), partial(2_050.0, 0.006, 0.02)], |_| 0.0, (9.0, 1.0));
        sum([tone, air, key])
    }

    /// Trombone or trumpet with a mute. Up to half strength the hand stays over it, above that it opens: wah.
    pub fn mute_brass(&mut self) -> Vec<f32> {
        let v = self.vel;
        let open = rise(v - 0.5, 0.35);
        let scoop = -(15.0 + 45.0 * v * self.luck.unit());
        let long = if self.held > 0.5 { 1.0 } else { 0.0 };
        let e = Expression { drift: 3.0, sigh: -20.0, ..self.expression(scoop, 0.07, 5.5, 17.0 * long, 0.35) };
        let p = self.pressure(0.032, 0.25, 0.2, 0.08);
        let (held, slow) = (self.held, 0.10 + 0.05 * self.luck.unit());
        let hand = move |t: f32| 430.0 + 1_150.0 * open * rise(t, slow) * (1.0 - 0.6 * rise(t - 0.6 * held, 0.5 * held + 0.05));
        let (f0, seed) = (self.hz, self.luck.next());
        let even = 0.20 / ((0.5 + 1.2 * v) * (1.0 + 0.6 * open)) * (f0 / 260.0).powf(0.6);
        let level = |t, n: f32, hz: f32| {
            let p = p.at(t, e.sway(t));
            let lips = 1.0 / (1.0 + (hz / (500.0 + 2_700.0 * p * (0.3 + v))).powi(2));
            let wah = 0.30 + 1.5 * resonance(hz, hand(t), 2.4);
            even * p * lips * wah * MUTE.gain(hz) * n.powf(0.15) * (1.0 + 0.08 * drift(seed ^ n as u64, t * 7.0))
        };
        let tone = tone::harmonics(self.secs, ALL, seed, |t| f0 * cents(e.cents(t)), level);
        let spit = tone::click(self.secs, &mut self.luck, 1_900.0, 1.0, 0.03, 0.03 + 0.05 * v);
        sum([tone, spit])
    }

    /// Trombones, bass trombone and tuba. What they lack in speed they have in weight; loud notes tear at the edge.
    pub fn low_brass(&mut self) -> Vec<f32> {
        let v = self.vel;
        let apart = if self.player == 0 { 0.0 } else { 4.0 * self.luck.either() };
        let e = Expression { drift: 2.5, sigh: -15.0, ..self.expression(-28.0 * (0.5 + v), 0.06, 4.6, if self.held > 1.0 { 4.0 } else { 0.0 }, 0.6) };
        let p = self.pressure(0.055 - 0.025 * v, 0.20, 0.25, 0.04);
        self.hz *= cents(apart);
        let soft = 190.0 + 0.9 * self.hz;
        let even = 0.17 * (self.hz / 98.0).powf(0.35) * v.powf(-0.45);
        let heard = (7_000.0 / self.hz) as usize;
        let tone = self.blow(heard, &e, &p, |n, hz, p| {
            let edge = soft + 1_900.0 * (p * v).powi(2);
            let bell = 0.55 + 0.6 * resonance(hz, 240.0, 1.2) + 0.5 * resonance(hz, 560.0, 1.5) + 0.35 * resonance(hz, 1_300.0, 1.5);
            even * bell * n.powf(-0.15) / (1.0 + (hz / edge).powf(2.3))
        });
        let held = self.held;
        let air = self.breath(&e, &p, (700.0, 0.010 + 0.014 * v), [0.0; 4]);
        sum([tone, tone::shape(air, |t| fade((t - held).max(0.0), 0.1))])
    }
}
