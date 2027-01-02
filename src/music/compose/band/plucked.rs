//! Strings that are plucked: keyboards, harps, lutes and basses.
use super::{
    Note,
    graph::{mix, mode, puff, strike},
    tone::{self, ALL, Body, Partial, cents, db, drift, fade, partial, place, ring, rise, sum},
};
use std::f32::consts::PI;
use tono_core::{catalog, dsl::Node};

/// How a string sounds before the box adds to it.
struct Strings {
    /// Cents and delay in seconds of every string that is plucked together, and its level.
    course: Vec<(f32, f32, f32)>,
    /// Where it is plucked, as a share of its length.
    place: f32,
    /// Stiffness, which spreads the upper partials.
    stiff: f32,
    /// How steeply partials get weaker.
    slope: f32,
    /// Above this frequency finger or plectrum are too wide.
    bright: f32,
    /// Seconds to fall by 60 dB for the lowest partials, and the frequency at which that time is halved.
    secs: f32,
    loss: f32,
    /// Seconds until the upper partials have opened.
    bloom: f32,
}

const GUITAR: Body = Body {
    peaks: &[(103.0, 0.55, 12.0), (204.0, 0.75, 13.0), (275.0, 0.5, 15.0), (392.0, 0.6, 12.0), (560.0, 0.55, 9.0), (1_100.0, 0.5, 2.5), (2_500.0, 0.4, 2.0)],
    floor: 0.5,
    rough: 2.5,
    seed: 11,
};
/// Large pear-shaped bowl with a thin table and three roses.
const OUD: Body = Body {
    peaks: &[(98.0, 0.5, 9.0), (172.0, 0.8, 9.0), (236.0, 0.7, 11.0), (345.0, 0.8, 9.0), (480.0, 0.7, 8.0), (820.0, 0.7, 4.0), (1_900.0, 0.5, 2.0)],
    floor: 0.38,
    rough: 3.0,
    seed: 23,
};
/// Small deep bowl at the end of a long neck: hardly any bass, a voice of its own around 500 Hz.
const SAZ: Body = Body {
    peaks: &[(262.0, 0.6, 9.0), (415.0, 0.8, 8.0), (560.0, 0.9, 7.0), (900.0, 0.7, 4.0), (1_700.0, 0.7, 2.5), (3_300.0, 0.6, 2.0)],
    floor: 0.34,
    rough: 3.0,
    seed: 37,
};
const LUTE: Body = Body {
    peaks: &[(131.0, 0.45, 10.0), (219.0, 0.6, 11.0), (352.0, 0.7, 10.0), (515.0, 0.7, 8.0), (760.0, 0.6, 6.0), (1_500.0, 0.6, 2.5), (2_900.0, 0.4, 2.0)],
    floor: 0.45,
    rough: 2.5,
    seed: 41,
};
const UPRIGHT: Body = Body {
    peaks: &[(61.0, 0.7, 7.0), (104.0, 0.9, 8.0), (168.0, 0.8, 7.0), (232.0, 0.6, 7.0), (420.0, 0.5, 4.0), (900.0, 0.5, 2.0)],
    floor: 0.4,
    rough: 2.0,
    seed: 53,
};

impl Note {
    /// Grand piano, played softly: stretched partials, three strings per note and the two-stage decay of a real soundboard.
    pub fn piano(&mut self) -> Node {
        let (f0, v) = (self.hz, self.vel);
        let sustain = 13.0 * (110.0 / f0).powf(0.55);
        let stretch = 0.00025 * (f0 / 220.0).powf(0.9);
        let mut strings = vec![];
        for n in (1..=40).map(|n| n as f32) {
            let f = f0 * n * (1.0 + stretch * n * n).sqrt();
            if f > 10_000.0 {
                break;
            }
            let hammer = (n * std::f32::consts::PI / 7.6).sin().abs() + 0.06;
            let level = 0.34 * hammer / n.powf(0.85) * (-f / (1_700.0 + 3_600.0 * v)).exp();
            let t60 = (sustain / (1.0 + 0.16 * (n - 1.0) + (f / 3_800.0).powi(2))).max(0.12);
            strings.push(mode(f, level * 0.60, t60 * 0.34));
            strings.push(mode(f * cents(0.9), level * 0.25, t60));
            strings.push(mode(f * cents(-1.1), level * 0.19, t60 * 0.9));
        }
        let wood = vec![mode(98.0, 0.05, 0.12), mode(187.0, 0.05, 0.10), mode(412.0, 0.025, 0.06)];
        let felt = puff(2_100.0, 0.6, 0.04, 0.07 * v);
        self.damped(mix([strike(strings), strike(wood), felt]), 0.4)
    }

    /// Nylon harp plucked near a third of the string.
    pub fn harp(&mut self) -> Node {
        let (f0, v) = (self.hz, self.vel);
        let sustain = 4.8 * (220.0 / f0).powf(0.42);
        let string = |n: f32| {
            let f = f0 * n * (1.0 + 0.00006 * n * n).sqrt();
            let pluck = (n * std::f32::consts::PI * 0.36).sin().abs() + 0.05;
            let level = 0.30 * pluck / n.powf(1.05) * (-f / (4_200.0 + 3_600.0 * v)).exp();
            mode(f, level, sustain / (1.0 + 0.35 * (n - 1.0) + (f / 5_000.0).powi(2)))
        };
        let strings = (1..=36).map(|n| string(n as f32)).filter(|m| m.freq < 11_000.0).collect();
        let board = vec![mode(118.0, 0.035, 0.22), mode(236.0, 0.04, 0.16), mode(415.0, 0.03, 0.10)];
        self.damped(mix([strike(strings), strike(board), puff(2_600.0, 0.8, 0.02, 0.05 * v)]), 0.6)
    }

    pub fn pizzicato(&mut self) -> Node {
        let f0 = self.hz * cents(5.0 * self.luck.either());
        let sustain = 0.62 * (220.0 / f0).powf(0.35);
        let string = |n: f32| {
            let f = f0 * n;
            let body = 1.0 + 0.9 * (-((f - 290.0) / 130.0).powi(2)).exp() + 0.6 * (-((f - 520.0) / 160.0).powi(2)).exp();
            let pluck = (n * std::f32::consts::PI * 0.22).sin().abs() + 0.04;
            mode(f, 0.34 * body * pluck / n.powf(1.2) * (-f / 2_100.0).exp(), sustain / (1.0 + 0.3 * (n - 1.0)))
        };
        let strings = (1..=20).map(|n| string(n as f32)).filter(|m| m.freq < 7_000.0).collect();
        self.damped(mix([strike(strings), puff(900.0, 0.8, 0.03, 0.07 * self.vel)]), 0.12)
    }

    /// Plucked double bass over a soft sine, so that the root also reads on small speakers.
    pub fn bass(&mut self) -> Node {
        let f0 = self.hz;
        let string = |n: f32| {
            let f = f0 * n * (1.0 + 0.00012 * n * n).sqrt();
            let pluck = (n * std::f32::consts::PI * 0.27).sin().abs() + 0.05;
            let body = 1.0 + 0.8 * (-((f - 190.0) / 120.0).powi(2)).exp();
            mode(f, 0.4 * pluck * body / n.powf(0.85) * (-f / 2_100.0).exp(), 3.4 / (1.0 + 0.45 * (n - 1.0)))
        };
        let strings = (1..=24).map(|n| string(n as f32)).collect();
        self.damped(mix([strike(strings), self.catalogue(catalog::Bass::finger(), 0.16), puff(700.0, 0.9, 0.03, 0.06 * self.vel)]), 0.2)
    }

    // ---------- Lutes ----------

    /// All strings of a course on their box. Every partial has the two stages of a real string: it swings across the table, which is heard and
    /// soon spent, and along it, which lasts.
    fn course(&mut self, s: &Strings, body: &Body, bend: impl Fn(f32) -> f32) -> Vec<f32> {
        let mut out = vec![0.0; (self.secs * super::RATE as f32) as usize];
        for &(tune, late, level) in &s.course {
            let f0 = self.hz * cents(tune);
            let mut partials = vec![];
            for n in (1..).map(|n| n as f32) {
                let f = f0 * n * ((1.0 + s.stiff * n * n) / (1.0 + s.stiff)).sqrt();
                if f > 12_000.0 {
                    break;
                }
                // The plectrum never hits the same spot twice.
                let comb = (n * PI * s.place).sin();
                let comb = comb + 0.06 * comb.signum();
                let gain = body.gain(f);
                let level = level * comb * n.powf(0.5 * (self.vel - 0.6) - s.slope) * gain * (-(f - f0) / s.bright).exp() * (1.0 + 0.12 * self.luck.either());
                // What the box radiates, the string loses.
                let secs = s.secs / (1.0 + (f / s.loss).powf(1.25)) / (1.0 + 0.35 * gain);
                let bloom = if n > 3.0 { s.bloom } else { 0.0 };
                partials.push(Partial { hz: f, level: level * 0.62, secs: secs * 0.48, bloom });
                partials.push(Partial { hz: f * cents(0.7), level: level * 0.38, secs, bloom });
            }
            let stop = (self.held - late, self.stop());
            let string = ring(self.secs - late, &partials, &bend, stop);
            // Fingertip and plectrum let go within a millisecond.
            place(&mut out, late, &tone::shape(string, |t| rise(t, 0.0009)));
        }
        out
    }

    /// The knock of the box under the pluck.
    fn knock(&mut self, body: &Body, level: f32, secs: f32) -> Vec<f32> {
        let peaks = body.peaks.iter().enumerate().map(|(i, &(f, gain, _))| {
            let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
            partial(f * cents(8.0 * self.luck.either()), sign * level * gain * (-f / 1_200.0).exp(), secs * (120.0 / f).powf(0.35))
        });
        let peaks: Vec<Partial> = peaks.collect();
        ring(self.secs.min(secs * 1.5), &peaks, |_| 0.0, (9.0, 1.0))
    }

    /// Nylon strings under bare fingers and a little nail.
    pub fn guitar(&mut self) -> Vec<f32> {
        let (f0, v) = (self.hz, self.vel);
        let strings = Strings {
            course: vec![(0.0, 0.0, 0.5)],
            place: 0.20 + 0.05 * self.luck.either() - 0.04 * v,
            stiff: 0.000_03,
            slope: 0.95,
            bright: 650.0 + 4_600.0 * v.powf(1.4),
            secs: 5.8 * (147.0 / f0).powf(0.45),
            loss: 1_600.0,
            bloom: 0.0,
        };
        // A hard pluck stretches the string for a moment. Long notes get a little life from the left hand.
        let hand = self.expression(0.0, 0.01, 4.9, if self.held > 0.8 { 4.0 } else { 0.0 }, 0.35);
        let string = self.course(&strings, &GUITAR, |t| 7.0 * v * v * (-t / 0.05).exp() + hand.cents(t));
        let nail = tone::click(self.secs, &mut self.luck, 2_300.0, 0.7, 0.012, 0.05 * v);
        let flesh = tone::click(self.secs, &mut self.luck, 420.0, 0.8, 0.03, 0.05 + 0.05 * v);
        sum([string, self.knock(&GUITAR, 0.05 + 0.05 * v, 0.22), nail, flesh])
    }

    /// Pairs of nylon strings without frets, struck with a long quill. Accents slide up into the note, long notes sing.
    pub fn oud(&mut self) -> Vec<f32> {
        let (f0, v) = (self.hz, self.vel);
        let gap = 0.002 + 0.0025 * self.luck.unit();
        let strings = Strings {
            course: vec![(0.9, 0.0, 0.34), (-1.7 + self.luck.either(), gap, 0.28)],
            place: 0.13 + 0.03 * self.luck.either(),
            stiff: 0.000_05,
            slope: 0.72,
            bright: 1_000.0 + 3_900.0 * v.powf(1.4),
            secs: 2.8 * (147.0 / f0).powf(0.40),
            loss: 1_500.0,
            bloom: 0.0,
        };
        let slide = if v > 0.55 { -(25.0 + 50.0 * (v - 0.55) + 20.0 * self.luck.either()) } else { 0.0 };
        let hand = self.expression(slide, 0.07, 5.3, if self.held > 0.6 { 10.0 } else { 0.0 }, 0.25);
        let string = self.course(&strings, &OUD, |t| 9.0 * v * v * (-t / 0.045).exp() + hand.cents(t));
        let quill = tone::click(self.secs, &mut self.luck, 3_100.0, 0.8, 0.010, 0.10 * v);
        let table = tone::click(self.secs, &mut self.luck, 640.0, 1.0, 0.025, 0.11 * (0.4 + v));
        sum([string, self.knock(&OUD, 0.07 + 0.08 * v, 0.20), quill, table])
    }

    /// Three steel strings on a neck as long as an arm. The upper partials open after the stroke and shimmer against each other.
    pub fn saz(&mut self) -> Vec<f32> {
        let (f0, v) = (self.hz, self.vel);
        let gap = 0.0015 + 0.002 * self.luck.unit();
        let even = (f0 / 390.0).powf(0.3) * (v / 0.7).powf(-0.25);
        let strings = Strings {
            course: vec![(0.4, 0.0, 0.26 * even), (-2.1, gap, 0.22 * even), (2.3 + 0.6 * self.luck.either(), 2.0 * gap, 0.20 * even)],
            place: 0.09 + 0.02 * self.luck.either(),
            stiff: 0.000_09,
            slope: 0.62,
            bright: 1_500.0 + 5_000.0 * v.powf(1.4),
            secs: 4.8 * (220.0 / f0).powf(0.5),
            loss: 2_600.0,
            bloom: 0.006,
        };
        let slide = if v > 0.7 { -60.0 - 25.0 * self.luck.unit() } else { 0.0 };
        let hand = self.expression(slide, 0.05, 5.6, if self.held > 0.7 { 7.0 } else { 0.0 }, 0.3);
        let string = self.course(&strings, &SAZ, |t| 10.0 * v * v * (-t / 0.06).exp() + hand.cents(t));
        let pick = tone::click(self.secs, &mut self.luck, 4_200.0, 0.9, 0.007, 0.07 * v);
        sum([string, self.knock(&SAZ, 0.04 + 0.05 * v, 0.12), pick])
    }

    /// Courses of gut close to the bridge, plucked with the flesh of the finger. The basses have a second string an octave above.
    pub fn lute(&mut self) -> Vec<f32> {
        let (f0, v) = (self.hz, self.vel);
        let gap = 0.002 + 0.002 * self.luck.unit();
        let bass = (1.0 - (self.key as f32 - 50.0) / 8.0).clamp(0.0, 1.0);
        let twin = (-1.4 + 0.6 * self.luck.either(), gap, 0.28 * (1.0 - 0.6 * bass));
        let strings = Strings {
            course: vec![(0.6, 0.0, 0.34), twin, (1_200.0 + 1.5, gap * 1.6, 0.17 * bass)],
            place: 0.145 + 0.025 * self.luck.either(),
            stiff: 0.000_04,
            slope: 0.85,
            bright: 1_100.0 + 3_600.0 * v.powf(1.4),
            secs: 3.4 * (196.0 / f0).powf(0.45),
            loss: 1_500.0,
            bloom: 0.0,
        };
        let hand = self.expression(0.0, 0.01, 5.0, if self.held > 0.9 { 4.0 } else { 0.0 }, 0.4);
        let string = self.course(&strings, &LUTE, |t| 5.0 * v * v * (-t / 0.05).exp() + hand.cents(t));
        let flesh = tone::click(self.secs, &mut self.luck, 1_500.0, 0.6, 0.014, 0.05 * v);
        sum([string, self.knock(&LUTE, 0.03 + 0.04 * v, 0.16), flesh])
    }

    /// Jazz bass under two fingers. The tone opens after the pluck; hard notes slide up, and the hardest slap the fingerboard.
    pub fn upright(&mut self) -> Vec<f32> {
        let (f0, v) = (self.hz, self.vel);
        let strings = Strings {
            course: vec![(0.0, 0.0, 0.6)],
            place: 0.27 + 0.04 * self.luck.either(),
            stiff: 0.000_10,
            slope: 0.62,
            bright: 380.0 + 1_800.0 * v.powf(1.4),
            secs: 4.8 * (55.0 / f0).powf(0.35),
            loss: 560.0,
            bloom: 0.022,
        };
        let slide = if v > 0.6 { -70.0 * self.luck.unit() } else { -12.0 };
        let hand = self.expression(slide, 0.075, 4.6, if self.held > 0.9 { 5.0 } else { 0.0 }, 0.4);
        let string = self.course(&strings, &UPRIGHT, |t| 8.0 * v * v * (-t / 0.07).exp() + hand.cents(t));
        let finger = tone::click(self.secs, &mut self.luck, 750.0, 0.7, 0.03, 0.05 + 0.10 * v);
        let slap = tone::click(self.secs, &mut self.luck, 1_900.0, 0.9, 0.035, 1.6 * (v - 0.78).max(0.0));
        sum([string, self.knock(&UPRIGHT, 0.05 + 0.08 * v, 0.18), finger, slap])
    }

    /// Harp string touched in its middle: only every second partial is left, over the ghost of the open string.
    pub fn flageolet(&mut self) -> Vec<f32> {
        let (f0, v) = (self.hz, self.vel);
        let secs = 3.0 * (523.0 / f0).powf(0.5);
        let partials = (1..=7).map(|n| n as f32).flat_map(|n| {
            let level = 0.5 * n.powf(-2.1) * if n > 1.0 { 0.35 + 0.6 * v } else { 1.0 } * (1.0 + 0.1 * self.luck.either());
            let secs = secs / (1.0 + 0.6 * (n - 1.0));
            [partial(f0 * n, level * 0.6, secs * 0.5), partial(f0 * n * cents(1.2), level * 0.4, secs)]
        });
        let mut partials: Vec<Partial> = partials.collect();
        partials.extend([(0.5, 0.05, 0.16), (1.5, 0.03, 0.10), (2.5, 0.015, 0.07)].map(|(r, level, secs)| partial(f0 * r, level, secs)));
        partials.extend([partial(118.0, 0.02, 0.2), partial(236.0, -0.025, 0.15)]);
        let string = ring(self.secs, &partials, |_| 0.0, (self.held, self.stop()));
        let skin = tone::click(self.secs, &mut self.luck, 1_200.0, 0.6, 0.025, 0.02 + 0.03 * v);
        sum([tone::shape(string, |t| rise(t, 0.003)), skin])
    }

    /// A tongue of steel between the teeth. The pitch stays; the mouth picks one overtone after the other. Soft notes stay dark, louder ones
    /// open from `o` to `i`, and every take moves the tongue a little differently.
    pub fn jaw_harp(&mut self) -> Vec<f32> {
        let (f0, v, seed) = (self.hz, self.vel, self.luck.next());
        let open = 620.0 + 1_500.0 * (v - 0.25).max(0.0) + 250.0 * self.luck.either();
        let (from, to, back) = match self.luck.next() % 4 {
            0 | 1 => (430.0, open, 0.45),
            2 => (open, 480.0, 0.0),
            _ => (520.0, open * 1.15, 0.9),
        };
        let mouth = move |t: f32| {
            let there = rise(t, 0.16) - back * rise(t - 0.20, 0.35);
            from * (to / from as f32).powf(there) * (1.0 + 0.06 * drift(seed, t * 5.0))
        };
        let level = |t: f32, n: f32, hz: f32| {
            let f1 = mouth(t);
            let vowel = 0.10 + 2.3 * tone::resonance(hz, f1, 7.0) + 0.8 * tone::resonance(hz, 2.3 * f1 + 500.0, 6.0) + 0.35 * tone::resonance(hz, 260.0, 2.0);
            let secs = 2.1 / (1.0 + (hz / 2_600.0).powi(2));
            0.16 * vowel * n.powf(-0.35) * (-hz / (2_400.0 + 2_600.0 * v)).exp() * (0.5 * fade(t, secs * 0.3) + 0.5 * fade(t, secs))
        };
        let bend = move |t: f32| f0 * cents(14.0 * v * (-t / 0.05).exp());
        let reed = tone::harmonics(self.secs, ALL, 0, bend, level);
        let (held, stop) = (self.held, self.stop());
        let reed = tone::shape(reed, |t| rise(t, 0.002) * fade((t - held).max(0.0), stop));
        let clack = tone::click(self.secs, &mut self.luck, 2_600.0, 1.2, 0.012, 0.10 * v);
        // Breath passes the same mouth.
        let air = tone::hiss(self.secs, &mut self.luck);
        let air = tone::shape(tone::band(&air, 5.0, mouth), |t| 0.05 * rise(t, 0.02) * fade(t, 0.5) * db(-6.0 + 8.0 * v));
        sum([reed, clack, air])
    }
}
