//! The orchestra: every instrument is synthesised once into a few samples, then played back at other pitches.
use super::{dsp::*, sample::Sample, synth::*};
use std::f32::consts::TAU;

/// What the score writes for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Inst {
    Piano,
    Harp,
    Pizzicato,
    Bass,
    Celesta,
    Bell,
    /// Section strings for chords and basses.
    Strings,
    /// First violins: closer and brighter, for melodies.
    Violins,
    /// Short, accented strings for ostinatos.
    Spiccato,
    Choir,
    Pad,
    Flute,
    Horn,
    Taiko,
    MidDrum,
    HighDrum,
    Rim,
    FrameDrum,
    Shaker,
    Cymbal,
    /// Rolled cymbal that grows for two seconds and stops at its peak.
    Swell,
}

/// A synthesised sound source; several instruments may share one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Timbre {
    Piano,
    Harp,
    Bass,
    Celesta,
    Bell,
    Strings,
    Choir,
    Pad,
    Flute,
    Horn,
    Taiko,
    MidDrum,
    HighDrum,
    Rim,
    FrameDrum,
    Shaker,
    Cymbal,
    Swell,
}
/// In order of first use, so that the title theme can start as soon as possible.
pub const TIMBRES: [Timbre; 18] = [
    Timbre::Piano,
    Timbre::Pad,
    Timbre::Strings,
    Timbre::Celesta,
    Timbre::Harp,
    Timbre::Flute,
    Timbre::Bass,
    Timbre::Horn,
    Timbre::Cymbal,
    Timbre::Swell,
    Timbre::FrameDrum,
    Timbre::Shaker,
    Timbre::Taiko,
    Timbre::MidDrum,
    Timbre::HighDrum,
    Timbre::Rim,
    Timbre::Bell,
    Timbre::Choir,
];

/// How an instrument plays its timbre.
#[derive(Clone, Copy, Debug)]
pub struct Patch {
    pub timbre: Timbre,
    pub gain: f32,
    /// Seat in the orchestra, -1 = left.
    pub pan: f32,
    /// Seconds; 0 keeps the attack of the sample.
    pub attack: f32,
    pub release: f32,
    /// Seconds to fall to `sustain`; only for sustained timbres.
    pub decay: f32,
    pub sustain: f32,
    /// Low-pass in Hz for a full-strength note; softer notes are darker.
    pub tone: f32,
    pub reverb: f32,
    pub chorus: bool,
    /// Vibrato depth in cents.
    pub vibrato: f32,
}

impl Inst {
    pub fn patch(self) -> Patch {
        let base = Patch {
            timbre: Timbre::Piano,
            gain: 1.0,
            pan: 0.0,
            attack: 0.0,
            release: 0.3,
            decay: 1.0,
            sustain: 1.0,
            tone: 20_000.0,
            reverb: 0.3,
            chorus: false,
            vibrato: 0.0,
        };
        match self {
            Inst::Piano => Patch { tone: 12_000.0, release: 0.35, reverb: 0.32, ..base },
            Inst::Harp => {
                Patch { timbre: Timbre::Harp, gain: 1.1, pan: -0.45, release: 0.9, tone: 14_000.0, reverb: 0.42, ..base }
            }
            Inst::Pizzicato => {
                Patch { timbre: Timbre::Harp, gain: 1.2, pan: 0.25, release: 0.12, tone: 4_200.0, reverb: 0.35, ..base }
            }
            Inst::Bass => {
                Patch { timbre: Timbre::Bass, gain: 0.8, pan: 0.12, release: 0.18, tone: 3_000.0, reverb: 0.12, ..base }
            }
            Inst::Celesta => Patch { timbre: Timbre::Celesta, gain: 1.25, pan: 0.4, release: 0.8, reverb: 0.5, ..base },
            Inst::Bell => Patch { timbre: Timbre::Bell, gain: 1.2, pan: 0.2, release: 2.5, tone: 14_000.0, reverb: 0.6, ..base },
            Inst::Strings => Patch {
                timbre: Timbre::Strings,
                gain: 0.75,
                attack: 0.16,
                release: 0.38,
                decay: 0.6,
                sustain: 0.85,
                tone: 12_000.0,
                reverb: 0.4,
                ..base
            },
            Inst::Violins => Patch {
                timbre: Timbre::Strings,
                gain: 1.5,
                pan: -0.25,
                attack: 0.09,
                release: 0.26,
                decay: 0.7,
                sustain: 0.85,
                tone: 20_000.0,
                reverb: 0.4,
                vibrato: 7.0,
                ..base
            },
            Inst::Spiccato => Patch {
                timbre: Timbre::Strings,
                gain: 1.9,
                pan: -0.15,
                attack: 0.008,
                release: 0.09,
                decay: 0.13,
                sustain: 0.3,
                tone: 12_000.0,
                reverb: 0.28,
                ..base
            },
            Inst::Choir => {
                Patch { timbre: Timbre::Choir, gain: 1.2, attack: 0.3, release: 0.7, reverb: 0.55, tone: 7_000.0, ..base }
            }
            Inst::Pad => Patch { timbre: Timbre::Pad, gain: 0.6, attack: 0.9, release: 1.6, reverb: 0.45, chorus: true, ..base },
            Inst::Flute => Patch {
                timbre: Timbre::Flute,
                gain: 0.62,
                pan: 0.15,
                attack: 0.05,
                release: 0.14,
                decay: 0.3,
                sustain: 0.88,
                reverb: 0.42,
                vibrato: 16.0,
                ..base
            },
            Inst::Horn => Patch {
                timbre: Timbre::Horn,
                gain: 1.15,
                pan: 0.3,
                attack: 0.06,
                release: 0.22,
                decay: 0.35,
                sustain: 0.8,
                tone: 6_000.0,
                reverb: 0.42,
                vibrato: 4.0,
                ..base
            },
            Inst::Taiko => Patch { timbre: Timbre::Taiko, gain: 1.15, reverb: 0.22, ..base },
            Inst::MidDrum => Patch { timbre: Timbre::MidDrum, gain: 1.7, pan: -0.3, reverb: 0.25, ..base },
            Inst::HighDrum => Patch { timbre: Timbre::HighDrum, gain: 1.6, pan: 0.3, reverb: 0.22, ..base },
            Inst::Rim => Patch { timbre: Timbre::Rim, gain: 1.1, pan: 0.4, reverb: 0.35, ..base },
            Inst::FrameDrum => Patch { timbre: Timbre::FrameDrum, gain: 1.5, pan: 0.1, reverb: 0.3, ..base },
            Inst::Shaker => Patch { timbre: Timbre::Shaker, gain: 1.8, pan: 0.45, reverb: 0.15, ..base },
            Inst::Cymbal => Patch { timbre: Timbre::Cymbal, gain: 1.3, pan: 0.2, release: 1.5, reverb: 0.3, ..base },
            Inst::Swell => Patch { timbre: Timbre::Swell, gain: 1.2, pan: -0.2, release: 0.5, reverb: 0.3, ..base },
        }
    }
}

impl Timbre {
    /// MIDI keys that get their own sample; drums have a single one and ignore pitch.
    pub fn zones(self) -> &'static [u8] {
        match self {
            Timbre::Piano => &[29, 34, 39, 44, 48, 52, 56, 60, 64, 68, 72, 76, 80, 84, 88, 93],
            Timbre::Harp => &[36, 42, 48, 53, 58, 63, 68, 73, 78, 83, 88, 93, 98],
            Timbre::Bass => &[26, 31, 36, 41, 46],
            Timbre::Celesta => &[60, 66, 72, 78, 84, 90, 96, 102],
            Timbre::Bell => &[50, 57, 64, 71, 78, 85],
            Timbre::Strings => &[30, 36, 42, 48, 53, 58, 63, 68, 73, 78, 83, 88, 94],
            Timbre::Choir => &[41, 46, 51, 56, 61, 66, 71, 76, 81],
            Timbre::Pad => &[36, 43, 50, 57, 64, 71, 78, 85],
            Timbre::Flute => &[57, 62, 67, 72, 77, 82, 87, 92],
            Timbre::Horn => &[36, 41, 46, 51, 56, 61, 66, 71, 76],
            _ => &[60],
        }
    }
    pub fn is_drum(self) -> bool {
        self.zones().len() == 1
    }

    pub fn synthesise(self) -> Vec<Sample> {
        self.zones().iter().map(|&key| self.zone(key)).collect()
    }

    fn zone(self, key: u8) -> Sample {
        let hz = key_hz(key as f32);
        match self {
            Timbre::Piano => piano(hz),
            Timbre::Harp => harp(hz),
            Timbre::Bass => bass(hz),
            Timbre::Celesta => celesta(hz),
            Timbre::Bell => bell(hz),
            Timbre::Strings => strings(hz),
            Timbre::Choir => choir(hz),
            Timbre::Pad => pad(hz),
            Timbre::Flute => flute(hz),
            Timbre::Horn => horn(hz),
            Timbre::Taiko => taiko(),
            Timbre::MidDrum => mid_drum(),
            Timbre::HighDrum => high_drum(),
            Timbre::Rim => rim(),
            Timbre::FrameDrum => frame_drum(),
            Timbre::Shaker => shaker(),
            Timbre::Cymbal => cymbal(),
            Timbre::Swell => swell(),
        }
    }
}

// ---------- Struck and plucked ----------

/// Felt piano: stretched partials, three strings per note and the two-stage decay of a real soundboard.
fn piano(hz: f32) -> Sample {
    let sustain = 13.0 * (110.0 / hz).powf(0.55);
    let mut x = silence((sustain * 0.55).clamp(1.2, 5.0));
    let stretch = 0.00025 * (hz / 220.0).powf(0.9);
    for n in 1..=40 {
        let n = n as f32;
        let f = hz * n * (1.0 + stretch * n * n).sqrt();
        if f > 9_000.0 {
            break;
        }
        let strike = (n * std::f32::consts::PI / 7.6).sin().abs() + 0.06;
        let amp = strike / n.powf(0.85) * (-f / 2_600.0).exp();
        let t60 = (sustain / (1.0 + 0.16 * (n - 1.0) + (f / 3_800.0).powi(2))).max(0.12);
        let phase = n * 1.7;
        ring(&mut x, f, amp * 0.62, t60 * 0.32, phase);
        ring(&mut x, f * cents(0.9), amp * 0.24, t60, phase + 0.4);
        ring(&mut x, f * cents(-1.1), amp * 0.18, t60 * 0.9, phase + 0.9);
    }
    knock(&mut x, 190.0, 0.8, 0.10, 0.07, 11);
    knock(&mut x, 1_300.0, 0.7, 0.035, 0.03, 12);
    soften_ends(&mut x, 0.0025, 0.4);
    Sample::one_shot(&x, hz)
}

/// Nylon harp plucked near a third of the string.
fn harp(hz: f32) -> Sample {
    let sustain = 4.6 * (220.0 / hz).powf(0.42);
    let mut x = silence((sustain * 0.7).clamp(0.8, 3.6));
    for n in 1..=36 {
        let n = n as f32;
        let f = hz * n * (1.0 + 0.00006 * n * n).sqrt();
        if f > 11_000.0 {
            break;
        }
        let pluck = (n * std::f32::consts::PI * 0.36).sin().abs() + 0.05;
        let amp = pluck / n.powf(1.1) * (-f / 5_000.0).exp();
        ring(&mut x, f, amp, sustain / (1.0 + 0.35 * (n - 1.0) + (f / 5_000.0).powi(2)), n * 2.1);
    }
    knock(&mut x, 240.0, 1.2, 0.12, 0.05, 21);
    knock(&mut x, 2_600.0, 0.8, 0.05, 0.018, 22);
    soften_ends(&mut x, 0.001, 0.3);
    Sample::one_shot(&x, hz)
}

/// Plucked double bass with a hint of finger noise.
fn bass(hz: f32) -> Sample {
    let mut x = silence(2.2);
    for n in 1..=24 {
        let n = n as f32;
        let f = hz * n * (1.0 + 0.00012 * n * n).sqrt();
        let pluck = (n * std::f32::consts::PI * 0.27).sin().abs() + 0.05;
        let body = 1.0 + 0.8 * (-((f - 190.0) / 120.0).powi(2)).exp();
        ring(&mut x, f, pluck * body / n.powf(1.1) * (-f / 1_300.0).exp(), 3.4 / (1.0 + 0.45 * (n - 1.0)), n * 0.9);
    }
    knock(&mut x, 420.0, 0.8, 0.12, 0.04, 31);
    soften_ends(&mut x, 0.0015, 0.4);
    Sample::one_shot(&x, hz)
}

/// Felt-hammered metal bars over wooden resonators.
fn celesta(hz: f32) -> Sample {
    let mut x = silence(2.4);
    let life = (523.0 / hz).powf(0.35);
    for (ratio, amp, t60) in
        [(1.0, 1.0, 3.2), (1.003, 0.35, 2.6), (2.0, 0.16, 1.4), (2.756, 0.22, 0.9), (5.404, 0.10, 0.35), (8.933, 0.04, 0.15)]
    {
        ring(&mut x, hz * ratio, amp, t60 * life, ratio);
    }
    knock(&mut x, 2_800.0, 0.8, 0.10, 0.02, 41);
    soften_ends(&mut x, 0.001, 0.4);
    Sample::one_shot(&x, hz)
}

/// Bronze temple bell; its minor third partial suits the modal themes.
fn bell(hz: f32) -> Sample {
    let mut x = silence(5.0);
    let life = (330.0 / hz).powf(0.4);
    let partials = [
        (0.5, 0.30, 9.0),
        (1.0, 0.75, 6.5),
        (1.189, 0.42, 5.0),
        (1.498, 0.22, 3.6),
        (2.0, 0.60, 4.2),
        (2.52, 0.16, 2.0),
        (2.67, 0.12, 1.8),
        (3.01, 0.18, 1.6),
        (4.17, 0.10, 0.9),
        (5.43, 0.06, 0.5),
        (6.80, 0.04, 0.3),
    ];
    for (ratio, amp, t60) in partials {
        ring(&mut x, hz * ratio, amp * 0.6, t60 * life, ratio * 2.0);
        ring(&mut x, hz * ratio * cents(2.5), amp * 0.4, t60 * life, ratio * 2.0 + 0.8);
    }
    knock(&mut x, 1_900.0, 0.7, 0.14, 0.03, 51);
    soften_ends(&mut x, 0.0015, 0.8);
    Sample::one_shot(&x, hz)
}

// ---------- Sustained ----------

/// Loop length in frames: 2.7 s for low notes; high ones fluctuate faster and need half of it.
fn loop_frames(hz: f32) -> usize {
    if hz > 400.0 { 1 << 16 } else { 1 << 17 }
}

/// Seamless loop drawn as a spectrum. Every harmonic becomes a narrow band of noise `spread` cents wide, which sounds
/// like that many slightly detuned players; `unison` (0..1) is the share of players exactly in tune, which steadies the level.
/// `air(hz)` adds breath or bow noise.
fn ensemble(hz: f32, spread: f32, unison: f32, amp: impl Fn(f32, f32) -> f32, air: impl Fn(f32) -> f32, seed: u32) -> Sample {
    let frames = loop_frames(hz);
    let bin = RATE / frames as f32;
    let root = (hz / bin).round();
    let mut rng = Rng::new(seed);
    let mut side = || {
        let (mut re, mut im) = (vec![0.0f32; frames], vec![0.0f32; frames]);
        let mut add = |k: usize, a: f32, phase: f32| {
            re[k] += a * phase.cos();
            im[k] += a * phase.sin();
        };
        for n in 1..=((15_000.0 / hz) as usize).min(90) {
            let centre = root * n as f32;
            let a = amp(n as f32, centre * bin);
            let sigma = centre * (cents(spread) - 1.0);
            if a < 1e-5 {
                continue;
            }
            let steady = if sigma < 0.6 { 1.0 } else { unison };
            add(centre as usize, a * steady, n as f32 * 1.3);
            if steady == 1.0 {
                continue;
            }
            let reach = (sigma * 3.0).ceil();
            let norm = a * (1.0 - steady * steady).sqrt() / (sigma * 1.77).sqrt();
            for d in -(reach as i32)..=reach as i32 {
                let g = (-(d as f32 / sigma).powi(2) * 0.5).exp();
                add((centre as i32 + d).max(1) as usize, norm * g, rng.unit() * TAU);
            }
        }
        for k in (20.0 / bin) as usize..(12_000.0 / bin) as usize {
            let a = air(k as f32 * bin);
            if a > 0.0 {
                add(k, a * bin.sqrt() * 0.1, rng.unit() * TAU);
            }
        }
        inverse_fft(&mut re, &mut im);
        re
    };
    let (left, other) = (side(), side());
    // Partly correlated sides: wide, yet solid when a phone sums them to mono.
    let right: Vec<f32> = left.iter().zip(&other).map(|(l, o)| l * 0.45 + o * 0.893).collect();
    Sample::looped(&[&left, &right], root * bin)
}

/// Resonance: gain at `hz` of a peak centred on `at`.
fn peak(hz: f32, at: f32, width: f32) -> f32 {
    1.0 / (1.0 + ((hz - at) / width).powi(2))
}

fn strings(hz: f32) -> Sample {
    let body = |f: f32| {
        0.45 + 0.6 * peak(f, 285.0, 70.0)
            + 0.7 * peak(f, 480.0, 120.0)
            + 0.55 * peak(f, 1_050.0, 260.0)
            + 0.75 * peak(f, 2_700.0, 900.0)
    };
    let amp = |n: f32, f: f32| body(f) / n.powf(0.8) * (-(f / 8_500.0).powf(1.5)).exp();
    let bow = |f: f32| 0.016 * peak(f, 2_800.0, 1_500.0);
    ensemble(hz, 8.5, 0.62, amp, bow, 61 + hz as u32)
}

/// Mixed choir singing "ah".
fn choir(hz: f32) -> Sample {
    // Higher voices shift their formants up a little.
    let up = 1.0 + 0.12 * ((hz - 200.0) / 500.0).clamp(0.0, 1.0);
    let vowel = |f: f32| {
        peak(f, 680.0 * up, 110.0)
            + 0.55 * peak(f, 1_120.0 * up, 130.0)
            + 0.24 * peak(f, 2_750.0 * up, 220.0)
            + 0.12 * peak(f, 3_700.0, 300.0)
    };
    let amp = |n: f32, f: f32| (0.05 + vowel(f)) / n.powf(0.75) * (-(f / 4_800.0).powi(2)).exp();
    let breath = |f: f32| 0.012 * vowel(f) + 0.004 * peak(f, 5_000.0, 2_000.0);
    ensemble(hz, 13.0, 0.5, amp, breath, 71 + hz as u32)
}

/// Airy pad: few, wide harmonics under a veil of breath.
fn pad(hz: f32) -> Sample {
    let amp = |n: f32, f: f32| {
        if n > 9.0 { 0.0 } else { n.powf(-1.7) * (1.0 + 0.5 * ((n as i32) % 2) as f32) * (-(f / 3_500.0).powi(2)).exp() }
    };
    let air = |f: f32| 0.012 * peak(f, 4_500.0, 2_200.0) + 0.02 * peak(f, hz * 2.0, hz * 0.25);
    ensemble(hz, 17.0, 0.45, amp, air, 81 + hz as u32)
}

/// Wooden flute: nearly pure when high, reedier when low.
fn flute(hz: f32) -> Sample {
    let bright = (620.0 / hz).clamp(0.45, 1.5);
    let amp = |n: f32, f: f32| {
        let shape = [1.0, 0.42, 0.26, 0.09, 0.06, 0.03, 0.015];
        shape.get(n as usize - 1).map_or(0.0, |a| a * bright.powf(n - 1.0)) * (-(f / 7_000.0).powi(2)).exp()
    };
    let breath =
        |f: f32| 0.028 * peak(f, hz, hz * 0.22) + 0.012 * peak(f, hz * 2.0, hz * 0.4) + 0.007 * peak(f, 3_200.0, 1_600.0);
    ensemble(hz, 0.0, 1.0, amp, breath, 91 + hz as u32)
}

/// Four French horns, mellow; the playback filter opens on loud notes.
fn horn(hz: f32) -> Sample {
    let amp = |n: f32, f: f32| {
        let rise = (n / 2.2).min(1.0);
        (0.5 + 0.5 * rise) * (1.0 + 0.7 * peak(f, 430.0, 160.0)) * (-(f / 1_250.0).powf(1.15)).exp() * n.powf(-0.25)
    };
    let breath = |f: f32| 0.004 * peak(f, 900.0, 500.0);
    ensemble(hz, 3.6, 0.8, amp, breath, 101 + hz as u32)
}

// ---------- Percussion ----------

/// Large barrel drum: deep skin, wooden shell and a slap that cuts through the orchestra.
fn taiko() -> Sample {
    let mut x = silence(1.7);
    membrane(&mut x, 64.0, 0.75, 1.0, 1.5);
    membrane(&mut x, 104.0, 0.5, 0.5, 0.75);
    membrane(&mut x, 141.0, 0.4, 0.3, 0.5);
    membrane(&mut x, 187.0, 0.3, 0.30, 0.35);
    membrane(&mut x, 246.0, 0.2, 0.22, 0.28);
    knock(&mut x, 380.0, 0.8, 0.75, 0.17, 111);
    knock(&mut x, 1_900.0, 0.6, 0.40, 0.05, 112);
    saturate(&mut x, 1.3);
    soften_ends(&mut x, 0.0004, 0.3);
    Sample::one_shot(&x, 1.0)
}

fn mid_drum() -> Sample {
    let mut x = silence(0.9);
    membrane(&mut x, 118.0, 0.55, 1.0, 0.7);
    membrane(&mut x, 189.0, 0.4, 0.5, 0.4);
    membrane(&mut x, 262.0, 0.3, 0.28, 0.28);
    knock(&mut x, 720.0, 0.7, 0.55, 0.11, 121);
    knock(&mut x, 2_800.0, 0.6, 0.30, 0.04, 122);
    saturate(&mut x, 1.2);
    soften_ends(&mut x, 0.0004, 0.2);
    Sample::one_shot(&x, 1.0)
}

/// Small rope-tensioned drum.
fn high_drum() -> Sample {
    let mut x = silence(0.4);
    membrane(&mut x, 372.0, 0.18, 1.0, 0.16);
    membrane(&mut x, 596.0, 0.12, 0.6, 0.11);
    membrane(&mut x, 851.0, 0.1, 0.35, 0.08);
    knock(&mut x, 3_300.0, 0.6, 1.0, 0.07, 131);
    soften_ends(&mut x, 0.0003, 0.1);
    Sample::one_shot(&x, 1.0)
}

/// Stick on the wooden shell.
fn rim() -> Sample {
    let mut x = silence(0.35);
    for (hz, amp, t60) in [(1_130.0, 1.0, 0.09), (1_740.0, 0.6, 0.06), (2_890.0, 0.35, 0.04), (610.0, 0.3, 0.07)] {
        ring(&mut x, hz, amp, t60, 0.3);
    }
    knock(&mut x, 3_000.0, 0.7, 0.5, 0.02, 141);
    soften_ends(&mut x, 0.0003, 0.1);
    Sample::one_shot(&x, 1.0)
}

fn frame_drum() -> Sample {
    let mut x = silence(0.9);
    membrane(&mut x, 92.0, 0.35, 1.0, 0.6);
    membrane(&mut x, 147.0, 0.25, 0.4, 0.4);
    membrane(&mut x, 210.0, 0.2, 0.25, 0.3);
    knock(&mut x, 480.0, 0.6, 0.35, 0.09, 151);
    soften_ends(&mut x, 0.0015, 0.2);
    Sample::one_shot(&x, 1.0)
}

fn shaker() -> Sample {
    let mut x = silence(0.14);
    let (mut rng, mut f) = (Rng::new(161), Svf::new(6_800.0, 1.1));
    for (i, o) in x.iter_mut().enumerate() {
        let t = i as f32 / RATE;
        *o = f.run(rng.signed()).1 * (t / 0.018).min(1.0) * (-(t - 0.018).max(0.0) / 0.022).exp();
    }
    soften_ends(&mut x, 0.001, 0.03);
    Sample::one_shot(&x, 1.0)
}

/// Dense inharmonic metal: hundreds of random partials whose highs fade first.
fn metal(secs: f32, seed: u32, life: impl Fn(f32) -> f32) -> Vec<f32> {
    let mut x = silence(secs);
    let mut rng = Rng::new(seed);
    for _ in 0..220 {
        let hz = 380.0 * (rng.unit() * 4.7).exp2() + rng.unit() * 700.0;
        let amp = (hz / 3_000.0).powf(0.35) * rng.range(0.3, 1.0);
        ring(&mut x, hz, amp, life(hz), rng.unit() * TAU);
    }
    x
}

fn cymbal() -> Sample {
    let mut x = metal(3.2, 171, |hz| 3.6 / (1.0 + hz / 4_500.0));
    knock(&mut x, 6_500.0, 0.5, 11.0, 0.9, 172);
    soften_ends(&mut x, 0.002, 0.8);
    Sample::one_shot(&x, 1.0)
}

pub const SWELL_SECS: f32 = 2.0;
fn swell() -> Sample {
    let mut x = metal(SWELL_SECS + 0.7, 181, |_| 60.0);
    let (mut rng, mut hiss) = (Rng::new(182), Svf::new(5_000.0, 0.5));
    let mut dark = Svf::default();
    for (i, o) in x.iter_mut().enumerate() {
        let t = i as f32 / RATE;
        let grow = (t / SWELL_SECS).min(1.0);
        if i % BLOCK == 0 {
            dark.tune(700.0 + 9_000.0 * grow * grow, 0.6);
        }
        let tail = (-(t - SWELL_SECS).max(0.0) / 0.16).exp();
        *o = dark.run(*o + hiss.run(rng.signed()).1 * 7.0).0 * grow.powf(2.4) * tail;
    }
    soften_ends(&mut x, 0.01, 0.05);
    Sample::one_shot(&x, 1.0)
}
