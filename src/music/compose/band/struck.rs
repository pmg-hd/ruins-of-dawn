//! Bars, bells, bowls, tongues and struck strings.
use super::{
    Note, RATE,
    graph::{mix, mode, puff, strike},
    tone::{self, Body, Partial, cents, fade, partial, place, ring, rise, sum},
};
use std::f32::consts::{PI, TAU};
use tono_core::dsl::Node;

/// Wide flat box with many bridges.
const SANTUR: Body = Body {
    peaks: &[(185.0, 0.5, 8.0), (310.0, 0.7, 8.0), (470.0, 0.7, 7.0), (760.0, 0.6, 4.0), (1_600.0, 0.6, 2.0), (3_600.0, 0.5, 1.5)],
    floor: 0.5,
    rough: 2.0,
    seed: 61,
};

impl Note {
    /// Metal bars and bowls: `(ratio, level, seconds)` per partial, each split in two that beat slowly against each other.
    pub fn bars(&mut self, partials: &[(f32, f32, f32)]) -> Node {
        let register = (520.0 / self.hz).powf(0.35);
        let mut modes = vec![];
        for (i, &(ratio, level, secs)) in partials.iter().enumerate() {
            let f = self.hz * ratio;
            let level = 0.34 * level * if i == 0 { 1.0 } else { 0.35 + 0.8 * self.vel };
            modes.push(mode(f, level * 0.62, secs * register));
            modes.push(mode(f + 0.35 + 0.25 * i as f32, level * 0.38, secs * register));
        }
        modes.retain(|m| m.freq < 16_000.0);
        let mallet = puff((self.hz * 3.0).min(5_000.0), 1.0, 0.015, 0.03 * self.vel);
        self.damped(mix([strike(modes), mallet]), self.secs.min(0.9))
    }

    pub fn timpani(&mut self) -> Node {
        let f = self.hz;
        let modes = [(1.0, 1.0, 1.7), (1.5, 0.75, 1.4), (1.98, 0.55, 1.1), (2.44, 0.38, 0.8), (2.89, 0.26, 0.6), (3.4, 0.2, 0.45), (4.1, 0.14, 0.3)];
        let skin = modes.map(|(r, g, t)| mode(f * r, 0.36 * g * if r > 1.0 { 0.5 + 0.7 * self.vel } else { 1.0 }, t)).to_vec();
        self.damped(mix([strike(skin), puff(420.0, 0.6, 0.09, 0.45 * self.vel)]), 0.7)
    }

    /// Four thin strings per note under light wooden hammers. Nobody damps them: they ring into each other.
    pub fn santur(&mut self) -> Vec<f32> {
        let (f0, v) = (self.hz, self.vel);
        let secs = 6.5 * (294.0 / f0).powf(0.55);
        let even = 0.12 * (f0 / 440.0).powf(0.25);
        let mut partials = vec![];
        for tune in [0.3, 2.6, -2.4, -0.9 + self.luck.either()] {
            for n in (1..=40).map(|n| n as f32) {
                let f = f0 * cents(tune) * n * (1.0 + 0.000_10 * n * n).sqrt();
                if f > 13_000.0 {
                    break;
                }
                let comb = (n * PI * 0.118).sin();
                let level =
                    even * (comb + 0.05 * comb.signum()) * n.powf(0.5 * (v - 0.6) - 0.75) * SANTUR.gain(f) * (-(f - f0) / (1_600.0 + 5_000.0 * v.powf(1.4))).exp();
                let secs = secs / (1.0 + (f / 2_900.0).powf(1.3));
                let uneven = 1.0 + 0.3 * self.luck.either();
                partials.extend([partial(f, 0.65 * level * uneven, 0.42 * secs), partial(f, 0.35 * level * uneven, secs)]);
            }
        }
        // Neighbours an octave and a twelfth above wake up softly.
        partials.extend([2.0, 3.0].map(|r| Partial { hz: f0 * r * cents(1.5), level: 0.016, secs, bloom: 0.25 }));
        let string = ring(self.secs, &partials, |t| 4.0 * v * (-t / 0.03).exp(), (self.held, self.stop()));
        let wood = [(930.0, 0.05, 0.035), (1_740.0, 0.045, 0.022), (2_900.0, 0.03, 0.014)];
        let wood = wood.map(|(f, level, secs)| partial(f * cents(40.0 * self.luck.either()), level * (0.4 + v), secs));
        let hammer = tone::click(self.secs, &mut self.luck, 3_400.0, 0.7, 0.006, 0.07 * v);
        sum([tone::shape(string, |t| rise(t, 0.0022)), self.tap(&wood), hammer])
    }

    /// What is hit besides the note itself: boxes, sticks and shells.
    fn tap(&self, partials: &[Partial]) -> Vec<f32> {
        let longest = partials.iter().map(|p| p.secs).fold(0.0, f32::max);
        ring(self.secs.min(1.4 * longest), partials, |_| 0.0, (9.0, 1.0))
    }

    /// Steel tongues on a wooden box, plucked by the thumbs. Far above the note the tongue itself clinks, and hard plucks shake the rings on it.
    pub fn kalimba(&mut self) -> Vec<f32> {
        let (f, v) = (self.hz, self.vel);
        let secs = 1.9 * (392.0 / f).powf(0.45);
        let skew = 1.0 + 0.02 * self.luck.either();
        let tongue = [
            partial(f, 0.42, secs * 0.55),
            partial(f * cents(1.6), 0.16, secs),
            partial(f * 2.0, 0.035 * (0.5 + v), secs * 0.4),
            partial(f * 5.45 * skew, 0.13 * (0.25 + v), 0.20),
            partial(f * 14.1 * skew, 0.05 * v, 0.06),
        ];
        let tongue = ring(self.secs, &tongue, |t| 9.0 * v * (-t / 0.02).exp(), (self.held, self.stop()));
        let thumb = 1.0 + 0.3 * self.luck.either();
        let knock = self.tap(&[partial(252.0, 0.07 * thumb, 0.09), partial(405.0, -0.05 * thumb, 0.07), partial(710.0, 0.03 * thumb, 0.04)]);
        let nail = tone::click(self.secs, &mut self.luck, 3_000.0, 1.0, 0.007, 0.08 * v);
        let rings = tone::high(&tone::grains(self.secs, &mut self.luck, |t| 900.0 * fade(t, 0.35)), 0.8, |_| 4_500.0);
        let rings = tone::shape(rings, |_| 0.5 * (v - 0.5).max(0.0));
        sum([tone::shape(tongue, |t| rise(t, 0.0015)), knock, nail, rings])
    }

    /// Rosewood bars over tubes, under yarn. The tube gives the note its round start and takes its length.
    pub fn marimba(&mut self) -> Vec<f32> {
        let (f, v) = (self.hz, self.vel);
        let secs = (2.1 * (131.0 / f).powf(0.85)).clamp(0.16, 2.6);
        let skew = 1.0 + 0.008 * self.luck.either();
        let bar = [
            partial(f, 0.50, secs * 0.6),
            partial(f * cents(1.0), 0.14, secs * 1.2),
            partial(f * 3.96 * skew, 0.15 * (0.25 + v), (secs * 0.28).max(0.05)),
            partial(f * 9.5 * skew, 0.07 * v, (secs * 0.10).max(0.03)),
            partial(f * 16.2, 0.025 * v * v, 0.03),
        ];
        let bar = ring(self.secs, &bar, |_| 0.0, (self.held.max(0.25), self.stop()));
        let yarn = tone::click(self.secs, &mut self.luck, (f * 1.6).clamp(260.0, 900.0), 0.6, 0.035, 0.10 + 0.14 * v);
        let core = tone::click(self.secs, &mut self.luck, 1_900.0, 0.8, 0.012, 0.10 * v * v);
        sum([tone::shape(bar, |t| rise(t, 0.003)), yarn, core])
    }

    /// Steel dome with tongues tuned to a note, its octave and its twelfth, under soft mallets. The upper two open late, as on a steel pan, and
    /// swing slowly against themselves.
    pub fn tongue_drum(&mut self) -> Vec<f32> {
        let (f, v) = (self.hz, self.vel);
        let secs = 4.2 * (262.0 / f).powf(0.4);
        let modes = [
            (1.0, 1.0, 1.0, 0.0),
            (2.0, 0.40 * (0.5 + 0.7 * v), 0.75, 0.014),
            (3.0, 0.20 * (0.3 + v), 0.5, 0.020),
            (4.03, 0.06 * (0.2 + v), 0.25, 0.0),
            (5.42, 0.05 * v, 0.10, 0.0),
            (6.77, 0.035 * v, 0.06, 0.0),
        ];
        let beat = 0.35 + 0.25 * self.luck.unit();
        let pair = |(i, &(ratio, level, share, bloom)): (usize, &(f32, f32, f32, f32))| {
            let (hz, secs) = (f * ratio, secs * share);
            let apart = beat * (1.0 + i as f32 * 0.6);
            [Partial { hz: hz - 0.3 * apart, level: 0.27 * level, secs: secs * 0.95, bloom }, Partial { hz: hz + 0.7 * apart, level: 0.08 * level, secs, bloom }]
        };
        let steel: Vec<Partial> = modes.iter().enumerate().flat_map(pair).collect();
        let steel = ring(self.secs, &steel, |t| 11.0 * v * v * (-t / 0.03).exp(), (self.held, self.stop()));
        let dome = self.tap(&[partial(141.0, 0.06, 0.16), partial(228.0, -0.05, 0.12), partial(373.0, 0.03, 0.08)]);
        let mallet = tone::click(self.secs, &mut self.luck, 900.0, 0.6, 0.02, 0.05 + 0.08 * v);
        sum([tone::shape(steel, |t| rise(t, 0.002)), dome, mallet])
    }

    /// Tongues cut into a hollow log, with rubber on the sticks: a short, hollow note and much wood.
    pub fn slit_drum(&mut self) -> Vec<f32> {
        let (f, v) = (self.hz, self.vel);
        let secs = 0.62 * (147.0 / f).powf(0.45);
        let skew = 1.0 + 0.012 * self.luck.either();
        let tongue = [
            partial(f, 0.52, secs),
            partial(f * 1.94 * skew, 0.06, secs * 0.45),
            partial(f * 2.71 * skew, 0.17 * (0.3 + v), secs * 0.34),
            partial(f * 4.38, 0.11 * (0.2 + v), secs * 0.2),
            partial(f * 6.9, 0.07 * v, 0.045),
        ];
        let tongue = ring(self.secs, &tongue, |t| 35.0 * v * (-t / 0.018).exp(), (9.0, 1.0));
        let hollow = tone::hiss(self.secs.min(0.2), &mut self.luck);
        let hollow = tone::shape(tone::band(&hollow, 3.0, |_| (f * 1.5).max(190.0)), |t| (0.25 + 0.35 * v) * rise(t, 0.001) * fade(t, 0.09));
        let stick = tone::click(self.secs, &mut self.luck, 1_250.0, 1.1, 0.022, 0.10 + 0.25 * v);
        sum([tone::shape(tongue, |t| rise(t, 0.0015)), hollow, stick])
    }

    /// Long brass tube under a rawhide hammer. Nothing sounds at the written pitch: the ear supplies it from the partials at 2, 3 and 4 times it.
    pub fn tubular(&mut self) -> Vec<f32> {
        let (f, v) = (self.hz, self.vel);
        let long = (370.0 / f).powf(0.3);
        let bright = 0.45 + 0.8 * v;
        let modes = [
            (0.617, 0.10, 8.0),
            (1.205, 0.28, 8.5),
            (2.0, 1.0, 7.5),
            (2.985, 0.75, 6.0),
            (4.14, 0.44 * bright, 4.4),
            (5.46, 0.28 * bright, 3.0),
            (6.93, 0.17 * bright, 1.9),
            (8.53, 0.10 * bright, 1.2),
            (10.3, 0.06 * v, 0.7),
        ];
        // A tube is never quite round, so that every partial is two.
        let pair = |(i, &(ratio, level, secs)): (usize, &(f32, f32, f32))| {
            let apart = 0.28 + 0.13 * i as f32;
            [partial(f * ratio - 0.3 * apart, 0.17 * level, secs * long * 0.95), partial(f * ratio + 0.7 * apart, 0.05 * level, secs * long)]
        };
        let tube: Vec<Partial> = modes.iter().enumerate().flat_map(pair).collect();
        let tube = ring(self.secs, &tube, |_| 0.0, (self.held, self.stop()));
        let hammer = tone::click(self.secs, &mut self.luck, 2_200.0, 0.7, 0.018, 0.12 * v);
        sum([tone::shape(tube, |t| rise(t, 0.0012)), hammer])
    }

    /// Steel tine in front of a magnet. The magnet sees a curve, not a line: soft notes are round, hard ones bark.
    pub fn electric_piano(&mut self) -> Vec<f32> {
        const CURVE: f32 = 3.0;
        let (f, v, held, stop) = (self.hz, self.vel, self.held, self.stop());
        let secs = (7.5 * (131.0 / f).powf(0.55)).min(11.0);
        let swing = (0.16 + 0.62 * v * v) * (262.0 / f).powf(0.25).min(1.2);
        let offset = 0.19 + 0.02 * self.luck.either();
        // The tine has a partial of its own, which is gone after a moment.
        let clink = f * 6.27 * (1.0 + 0.01 * self.luck.either());
        let clink_level = if clink < 9_000.0 { 0.030 * v } else { 0.0 };
        let wave = |hz: f32, i: usize| (i as f64 * hz as f64 / RATE as f64).fract() as f32 * TAU;
        let mut before = None;
        let magnet = |i: usize| {
            let t = i as f32 / RATE as f32;
            let body = 0.7 * fade(t, secs) + 0.3 * fade(t, secs * 0.25);
            let tine = swing * body * rise(t, 0.0012) * wave(f, i).sin() + clink_level * fade(t, 0.28) * wave(clink, i).sin();
            let field = 1.0 / (1.0 + CURVE * (fade((t - held).max(0.0), stop) * tine - offset).powi(2));
            // A coil hears how fast the field changes.
            let change = field - before.unwrap_or(field);
            before = Some(field);
            change * RATE as f32 / (TAU * f)
        };
        let coil: Vec<f32> = (0..(self.secs * RATE as f32) as usize).map(magnet).collect();
        let phase = self.luck.unit();
        // The amplifier throbs a little under long notes.
        let throb = |t: f32| if held > 0.9 { 1.0 - 0.10 * rise(t, 0.6) * (1.0 + (TAU * (4.6 * t + phase)).sin()) } else { 1.0 };
        let mut out = tone::shape(tone::low(&coil, 0.6, |_| 3_200.0 + 3_500.0 * v), |t| throb(t) * 0.55 * (f / 262.0).powf(0.16) / (0.35 + swing));
        place(&mut out, 0.0, &tone::click(self.secs, &mut self.luck, 330.0, 0.8, 0.03, 0.03 + 0.03 * v));
        place(&mut out, held, &tone::click(stop, &mut self.luck, 210.0, 0.8, 0.04, 0.02));
        out
    }
}
