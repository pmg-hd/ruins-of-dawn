//! Measures every instrument: nobody can listen to a test. The gallery writes what the ear has to judge.
use super::*;
use crate::{
    music::compose::score::{Layer, Note as Written, Piece},
    types::Music,
};
use std::f32::consts::TAU;
use tono_core::dsp::{dbfs, loudness_lufs_gated};

/// The instruments that the levels brought along. The ones before them are heard in recordings that stay as they are.
fn newer() -> impl Iterator<Item = Inst> {
    Inst::ALL.into_iter().skip(Guitar as usize)
}
fn pitched() -> impl Iterator<Item = Inst> {
    newer().filter(|i| !i.is_drum())
}
/// Keys from the lowest to the highest, `step` apart.
fn keys(inst: Inst, step: usize) -> Vec<u8> {
    let (low, high) = inst.habits().range;
    (low..high).step_by(if inst.is_drum() { 1 } else { step }).chain([high]).collect()
}
/// Loudness of a note as the recording levels it.
fn loudness(mut x: Vec<f32>) -> f32 {
    x.resize(x.len().max(RATE as usize), 0.0);
    loudness_lufs_gated(&[&x], RATE)
}

/// How far the sound is from `f`, in cents: the mean speed at which its phase runs away from a clock at `f`, weighted by power.
fn off_pitch(x: &[f32], f: f32) -> f32 {
    let window = (4.0 * RATE as f32 / f).max(RATE as f32 * 0.02) as usize;
    let hop = (window / 8).max(8);
    let clock = |i: usize| (TAU as f64 * (i as f64 * f as f64 / RATE as f64).fract()).sin_cos();
    let still: Vec<(f64, f64)> = x.iter().enumerate().map(|(i, &v)| (clock(i), v as f64)).map(|((s, c), v)| (v * c, -v * s)).collect();
    let frames: Vec<(f64, f64)> = still
        .windows(window)
        .step_by(hop)
        .map(|w| {
            let bell = |i: usize| 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / window as f64).cos();
            w.iter().enumerate().fold((0.0, 0.0), |a, (i, v)| (a.0 + v.0 * bell(i), a.1 + v.1 * bell(i)))
        })
        .collect();
    let turn = frames.windows(2).fold((0.0, 0.0), |a, p| {
        let ((a0, b0), (a1, b1)) = (p[0], p[1]);
        (a.0 + a1 * a0 + b1 * b0, a.1 + b1 * a0 - a1 * b0)
    });
    let hz = turn.1.atan2(turn.0) as f32 / TAU * RATE as f32 / hop as f32;
    1_200.0 * (1.0 + hz / f).log2()
}

#[test]
fn in_tune_over_the_whole_range() {
    let mut wrong = vec![];
    for inst in pitched() {
        // A tubular bell has nothing at its pitch; its strongest partial is an octave above.
        let partial = if inst == TubularBell { 2.0 } else { 1.0 };
        for key in keys(inst, 6) {
            let x = play(inst, key, 1.1, 0.55, key as u64);
            // Bends into the note are over by then, and the note is not yet.
            let middle = &x[RATE as usize / 5..RATE as usize];
            let off = off_pitch(middle, hz(key as f32) * partial);
            if off.abs() > 6.0 {
                wrong.push(format!("{inst:?} {key}: {off:.1} cents"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn clean_from_start_to_end() {
    let mut wrong = vec![];
    for inst in newer() {
        for (key, held, vel) in keys(inst, 12).into_iter().zip([(0.12, 1.0), (0.9, 0.4), (0.4, 0.8), (1.6, 0.6)].into_iter().cycle()).map(|(k, (h, v))| (k, h, v)) {
            let x = play(inst, key, held, vel, 3);
            let peak = x.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            assert!(x.iter().all(|v| v.is_finite()), "{inst:?} {key}");
            assert!((0.02..4.5).contains(&peak), "{inst:?} {key}: peak {peak}");
            let edge = |x: &[f32]| x.iter().fold(0.0f32, |m, v| m.max(v.abs())) / peak;
            let (start, end) = (edge(&x[..2]), edge(&x[x.len() - 3..]));
            if start > 0.08 || end > 0.002 {
                wrong.push(format!("{inst:?} {key} {held}: starts at {start}, ends at {end}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Treble, two milliseconds at a time.
fn treble(x: &[f32]) -> Vec<f32> {
    let high: Vec<f32> = x.windows(4).map(|w| w[0] - 3.0 * w[1] + 3.0 * w[2] - w[3]).collect();
    high.chunks(96).map(|c| (c.iter().map(|v| v * v).sum::<f32>() / c.len() as f32).sqrt()).collect()
}

#[test]
fn no_clicks_inside_a_note() {
    let mut wrong = vec![];
    // Keys, buttons and rings on the tongues are meant to be heard.
    for inst in pitched().filter(|i| !matches!(i, SqueezeBox | ElectricPiano | Kalimba)) {
        for key in keys(inst, 12) {
            let x = play(inst, key, 0.9, 0.7, 9);
            let loudest = x.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            let t = treble(&x);
            // After the attack nothing may stick out of its surroundings.
            for i in 40..t.len().saturating_sub(5) {
                let around = t[i - 4..i - 1].iter().chain(&t[i + 2..i + 5]).copied().fold(1e-4 * loudest, f32::max);
                if t[i] > 6.0 * around {
                    wrong.push(format!("{inst:?} {key}: a click {:.3} s in, {:.1} times its surroundings", i as f32 * 0.002, t[i] / around));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn as_loud_in_every_register() {
    let mut wrong = vec![];
    for inst in pitched() {
        let level = |key: u8| loudness(play(inst, key, 0.8, 0.7, 5));
        let typical = inst.reference().iter().map(|&k| level(k)).sum::<f32>() / inst.reference().len() as f32;
        let row: Vec<(u8, f32)> = keys(inst, 6).into_iter().map(|k| (k, level(k) - typical)).collect();
        println!("{inst:?}: {}", row.iter().map(|(k, l)| format!("{k} {l:+.1}")).collect::<Vec<_>>().join(", "));
        if row.iter().any(|r| r.1.abs() > 5.0) {
            wrong.push(inst);
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn force_changes_the_colour() {
    // Share of the sound above four times the note, in dB.
    let colour = |inst: Inst, vel: f32| {
        let key = inst.reference()[0];
        let x = play(inst, key, 0.6, vel, 2);
        let (mut low, pole) = (0.0f32, 1.0 - (-TAU * 4.0 * hz(key as f32) / RATE as f32).exp());
        let (all, above) = x.iter().fold((0.0, 0.0), |(all, above), v| {
            low += pole * (v - low);
            (all + v * v, above + (v - low).powi(2))
        });
        dbfs((above / all as f32).sqrt())
    };
    for inst in [Guitar, Oud, Saz, Lute, Upright, Santur, ElectricPiano, Chalumeau, MuteBrass, LowBrass, SqueezeBox, WoodFlute] {
        let (soft, hard) = (colour(inst, 0.3), colour(inst, 0.95));
        println!("{inst:?}: {soft:.1} dB when soft, {hard:.1} when hard");
        assert!(hard > soft + 0.8, "{inst:?}");
    }
}

#[test]
fn no_two_takes_are_the_same() {
    for inst in newer() {
        let key = inst.reference()[0];
        let [a, b] = [1, 2].map(|take| play(inst, key, 0.5, 0.7, take));
        let (apart, power) = a.iter().zip(&b).fold((0.0, 0.0), |(d, p), (a, b)| (d + (a - b).powi(2), p + a * a));
        assert!(apart > 1e-4 * power, "{inst:?}");
        assert_eq!(a, play(inst, key, 0.5, 0.7, 1), "{inst:?} plays the same take the same way");
    }
}

/// Processor time of this thread, which other programs do not disturb.
fn busy() -> f64 {
    let read = std::fs::read_to_string("/proc/thread-self/schedstat").unwrap_or_default();
    read.split(' ').next().and_then(|n| n.parse::<f64>().ok()).unwrap_or(0.0) / 1e6
}

#[test]
#[ignore = "measures, on Linux and in release"]
fn render_time() {
    let cost = |inst: Inst| {
        let start = busy();
        inst.reference().iter().for_each(|&key| _ = play(inst, key, 1.0, 0.7, 1));
        (busy() - start) / inst.reference().len() as f64
    };
    let concert = Inst::ALL[..Guitar as usize].iter().map(|&i| cost(i)).fold(0.0, f64::max);
    for inst in Inst::ALL {
        let ms = cost(inst);
        println!("{:<14} {ms:>6.1} ms for a note of a second", format!("{inst:?}"));
        assert!(ms < concert * 1.5, "{inst:?} takes {ms} ms, the slowest of the concert instruments {concert}");
    }
}

/// Prints a fingerprint of every instrument, to see which ones a change has touched.
#[test]
#[ignore = "prints fingerprints"]
fn fingerprints() {
    use std::hash::{DefaultHasher, Hasher};
    for inst in Inst::ALL {
        let mut h = DefaultHasher::new();
        for (i, key) in [36u8, 48, 55, 60, 61, 74, 88].into_iter().enumerate() {
            for (held, vel) in [(0.2, 0.3), (0.9, 0.7), (2.1, 0.95)] {
                for x in play(inst, key, held, vel, 11 + i as u64) {
                    h.write_u32(x.to_bits());
                }
            }
        }
        println!("{inst:?} {:016x}", h.finish());
    }
}

// ---------- For the ear ----------

/// What an instrument plays in the gallery: tempo, metre, number of bars and a line in the notation of the score. For drums the keys are strokes.
pub(crate) fn phrase(inst: Inst) -> Option<(f32, u32, u32, &'static str)> {
    Some(match inst {
        Guitar => (88.0, 3, 8, "D3+A3+F#4:1 A4:1 B4:1 | G2+G#4:1.5 F#4:.5 E4:1 | E3+B3:1 D4:.5 E4:.5 G#4:1 | A2+A4:3 | B2+F#4:1 D5:1 C#5:1 | G2+B4:1.5 A4:.5 G#4:1 | A2+E4:1 F#4:.5 E4:.5 C#4:1 | D3+A3+D4:3"),
        Oud => (72.0, 4, 6, "D3:1.5 D3:.5 A3:2 | Bb3:.75 A3:.25 G3:.5 F#3:.5 Eb3:1 D3:1 | r:.5 D4:.5 Eb4:.5 F#4:.5 G4:1.5 F#4:.5 | Eb4:.25 F#4:.25 Eb4:.25 D4:.25 C4:.5 Bb3:.5 A3:2 | G3:.5 A3:.5 Bb3:.5 G3:.5 F#3:1 Eb3:1 | D3:.25 D3 D3 D3 D3 D3 D3 D3 D3:2"),
        Saz => (112.0, 7, 4, "D4:1 A4:1 D4:1 B4:1 C#5:1 A4:2 | G#4:1 A4:.5 G#4:.5 F#4:1 E4:1 F#4:1 D4:2 | D4:.5 E4:.5 F#4:1 A4:1 D5:2 C#5:.5 B4:.5 A4:1 | E5:1 D5:.5 C#5:.5 B4:1 A4:1 D4+A4+D5:3"),
        Lute => (96.0, 6, 4, "G2+D4:2 Bb3:1 D4:2 E4:1 | F2+F4:2 E4:1 D4:1 C4:1 A3:1 | Bb2+D4:1.5 C4:.5 Bb3:1 C3+G3:2 A3:1 | G2+D3+Bb3+G4:6"),
        Upright => (132.0, 4, 6, "G1:1.33 G1:.67 B1:1 D2:1 | F2:1 E2:1 D2:.67 Db2:.33 C2:1 | Eb2:1 G2:1 Bb2:1 A2:1 | G2:1.33 D2:.67 B1:1 A1:1 | G1:1 D2:1 F2:1 Gb2:1 | G2:1 G1:3"),
        Flageolet => (60.0, 5, 4, "D5:1 A5:1 E5:1 B5:2 | G#5:1 C5:1 F#5:1 D5:2 | Bb5:1 E5:1 G#5:1 C6:2 | D6:1 A5:1 D5:3"),
        JawHarp => (100.0, 3, 6, "D2:1 D2:.5 D2:.5 D2:1 | D2:.5 D2:.5 D2:1 D2:1 | D2:1 D2:.5 D2:.5 D2:1 | D2:3 | D2:.5 D2 D2 D2 D2 D2 | D2:3"),
        Santur => (104.0, 7, 4, "D4:.5 A4 D5 A4 E4 B4 F#5 B4 E5 D5 B4 A4 G#4 A4 | B4:.5 D5 F#5 D5 A4 E5 D5 B4 A5:1 G#5:.5 F#5:.5 E5:1 | D5:.25 D5 D5 D5 C#5 C#5 C#5 C#5 B4 B4 B4 B4 A4 A4 A4 A4 F#4:1 A4:1 D4:1 | D4+A4+D5:7"),
        Kalimba => (116.0, 4, 6, "C4:1 G4:.5 A4:.5 E5:1 D5:1 | F4:1 C5:.5 A4:.5 G4:1 E4:1 | C4:.5 E4 G4 C5 Bb4 G4 E5 D5 | F4:1 A4:.5 C5:.5 D5:2 | G5:.5 E5 D5 C5 A4 G4 E4 G4 | C4+G4+C5:4"),
        Marimba => (120.0, 4, 6, "A2:1 E3:.5 C4:.5 D4:.5 E4:.5 G4:1 | A2:1 E3:.5 A3:.5 C4:.5 D4:.5 E4:1 | F2:1 C3:.5 A3:.5 C4:.5 E4:.5 A4:1 | G2:1 D3:.5 B3:.5 D4:.5 G4:.5 B4:1 | C5:.25 C5 C5 C5 A4 A4 A4 A4 G4 G4 G4 G4 E4 E4 E4 E4 | A2+E3+A3+E4:4"),
        TongueDrum => (84.0, 4, 6, "F3:1 C4:.5 D4:.5 A4:1 G4:1 | Bb3:1 F4:.5 G4:.5 D5:2 | G3:1 D4:.5 F4:.5 C5:1 A4:1 | C4:1 G4:.5 A4:.5 E5:2 | F4:.5 A4 C5 D5 C5 A4 G4 F4 | F3+C4+A4:4"),
        SlitDrum => (126.0, 7, 4, "A2:1 A2:.5 E3:.5 A2:1 E3:1 D3:1 A2:1 E3:1 | A2:1 Bb2:1 A2:1 E3:.5 E3:.5 D3:1 A2:2 | A2:.5 A2 E3 A2 A2 E3 A2 E3 G3 E3 D3 E3 A2 A2 | A2+E3:7"),
        TubularBell => (66.0, 4, 4, "D4:4 | A4:2 G4:2 | E4:2 F4:2 | D4+A4:4"),
        ElectricPiano => (92.0, 4, 6, "D3+C4+F4+A4:1.5 G3+B3+F4+A4:2.5 | C3+B3+E4+G4:1.5 A2+G3+C4+E4:2.5 | r:.5 E5:.5 G5:.5 A5:1 G5:.5 E5:.5 D5:.5 | C5:1 B4:.5 G4:2.5 | F2+E3+A3+C4:2 G2+F3+B3+D4:2 | C3+G3+B3+E4:4"),
        Fiddle => (63.0, 3, 6, "D4:1.5 A4:1 B4:.5 | C5:1 B4:.5 A4:.5 G4:1 | E4:.5 F4:.25 E4:.25 D4:2 | A4:1 D5:1.5 E5:.5 | F5:.5 E5:.5 D5:.5 C5:.5 B4:.5 G4:.5 | A4:3"),
        HurdyGurdy => (108.0, 6, 4, "D3+A3+D4:2 F4:1 E4:1 F4:1 G4:1 | D3+A3+A4:3 G4:1 F4:1 E4:1 | D3+A3+C5:2 B4:1 A4:2 G4:1 | D3+A3+D4:6"),
        BowedMetal => (60.0, 5, 3, "A2+E4:5 | B3:2.5 Eb4:2.5 | A2+A3+G#4:5"),
        Glass => (60.0, 5, 4, "D5:2 G#5:3 | E5:1 F#5:1 C6:3 | A5:2 D5+A5:3 | D5+G#5+E6:5"),
        Organ => (80.0, 5, 4, "A2+E3+C4:5 | F2+C3+A3+C4:3 D#4:2 | D3+A3+B3+D4+F4:3 E4:2 | A2+E3+A3+C#4+E4+A4:5"),
        SqueezeBox => (126.0, 4, 6, "G4:1 B4:.5 D5:.5 F5:1 D5:1 | Eb5:1 D5:.5 C5:.5 B4:1 r:1 | C4+Eb4+G4:.5 r:.5 C4+Eb4+G4:.5 r:.5 D5:.75 Eb5:.25 D5:1 | G4:1 F4:.5 D4:.5 B4:2 | G5:.5 F5 Eb5 D5 C5 B4 A4 B4 | G3+D4+G4+B4:4"),
        Ney => (66.0, 4, 5, "A4:3 Bb4:.5 A4:.5 | G4:.5 F#4:.5 Eb4:1 D4:2 | r:1 A4:.5 Bb4:.5 D5:2 | Eb5:.5 D5:.25 C5:.25 Bb4:1 A4:2 | D4:4"),
        Duduk => (56.0, 4, 4, "A3:1.5 Bb3:.5 C4:2 | D4:1 C4:.5 Bb3:.5 A3:2 | F3:1 G3:1 A3:.75 Bb3:.25 A3:1 | G3:4"),
        Ocarina => (120.0, 7, 4, "A4:1 C5:1 D5:1 E5:2 D5:1 C5:1 | Bb4:1 A4:3 r:3 | E5:.5 G5:.5 E5:1 D5:1 C5:.5 Bb4:.5 A4:1 C5:2 | A4:7"),
        WoodFlute => (72.0, 3, 8, "D5:1.5 E5:.5 F#5:1 | A5:2 G#5:1 | F#5:.75 E5:.25 D5:2 | B4:1 D5:1 E5:1 | F#5:1.5 A5:.5 B5:1 | C#6:2 A5:1 | G#5:.5 F#5:.5 E5:2 | D5:3"),
        Recorder => (104.0, 6, 4, "G5:2 A5:1 Bb5:1.5 A5:.5 G5:1 | F5:2 D5:1 F5:1 G5:1 A5:1 | Bb5:1 C6:1 D6:1 C6:1.5 Bb5:.5 A5:1 | G5:6"),
        Chalumeau => (60.0, 5, 4, "D3:2 F3:1 G#3:2 | G3:1.5 F3:.5 E3:1 C3:2 | Bb2:1 D3:1 F#3:1 A3:2 | D3:5"),
        MuteBrass => (116.0, 4, 6, "r:1 D4:.67 F4:.33 G4:1 r:1 | Bb4:.67 B4:.33 G4:1 F4:2 | r:1 D4:.67 Eb4:.33 F4:.67 D4:.33 B3:1 | G3:3 r:1 | D5:1 r:.67 D5:.33 Bb4:.67 G4:.33 F4:1 | G4:4"),
        LowBrass => (96.0, 5, 4, "A1:2 A1:1 C2:1 E2:1 | D#2:3 E2:2 | F2:1.5 E2:.5 D2:1 C2:1 B1:1 | A1+E2+A2:5"),
        HandDrum => (96.0, 4, 6, "C4:1 C#4:.5 C#4:.5 C4:1 C#4:1 | C4:.5 D4:.25 D4:.25 C#4:.5 C4:.5 r:.5 C#4:.5 D#4:1 | C4:1 C#4:.25 D4 C#4 D4 C4:.5 C4:.5 C#4:1 | E4:1 E4:1 F4:2 | C4:.5 C#4:.25 D4:.25 C#4:.5 D4:.5 C4:.5 D#4:.5 C#4:1 | C4:1 r:3"),
        BigFrame => (69.0, 3, 6, "C4:2 C#4:1 | C4:1.5 C4:.5 C#4:1 | D4:2 C#4:.5 C#4:.5 | C4:3 | D4:1 D4:1 C#4:1 | C4:3"),
        FieldDrum => (104.0, 6, 5, "C4:2 C4:1 C4:1 C4:1 C4:1 | D4:2 C4:1 D4:2 D#4:1 | E4:2 E4:1 E4:1.5 E4:.5 E4:1 | C#4:1 C#4:1 C#4:1 C4:1 D#4:2 | D4:6"),
        SeedRattle => (126.0, 7, 4, "C4:1 C#4:1 C4:1 C#4:1 C4:1 C#4:1 C#4:1 | C4:1 C#4:.5 C#4:.5 C4:2 C4:1 C#4:1 C#4:1 | D4:2 C4:2 D4:3 | C4:7"),
        RainStick => (60.0, 4, 3, "C4:4 | C#4:2 C#4:2 | C4:4"),
        Anvil => (116.0, 4, 5, "C4:2 C#4:.67 C#4:.33 C4:1 | C4:1 D4:1 C4:1 C#4:1 | D4:1 D4:.67 D4:.33 D4:1 D#4:1 | C4:1.67 C#4:.33 D4:1 C4:1 | C4:4"),
        Brushes => (92.0, 4, 6, "D#4:1 C4:1 C#4:1 C4:1 | D#4:1 C4:.5 C4:.5 C#4:1 D4:1 | C#4:1 C4:1 C#4:.5 C4:.5 C4:1 | D#4:1 D4:1 D#4:1 C4:.5 C4:.5 | C#4:1 C4:1 C#4:1 C4:1 | D4:4"),
        _ => return None,
    })
}

/// A scale through the whole range from soft to loud, or every stroke of a drum at three levels.
fn scale(inst: Inst) -> Vec<Written> {
    let (low, high) = inst.habits().range;
    if inst.is_drum() {
        let gap = if matches!(inst, RainStick) { 6.0 } else { 2.0 };
        let strokes = (low..=high).flat_map(|key| [0.35, 0.65, 0.95].map(|vel| (key, vel)));
        return strokes.enumerate().map(|(i, (key, vel))| Written { at: i as f32 * gap, len: gap, key, vel, inst }).collect();
    }
    let keys: Vec<u8> = (low..=high).filter(|k| [0, 2, 4, 5, 7, 9, 11].contains(&(k % 12))).collect();
    let len = if inst.habits().attack > 0.08 { 3.0 } else { 1.0 };
    keys.iter().enumerate().map(|(i, &key)| Written { at: i as f32 * len, len, key, vel: 0.3 + 0.65 * i as f32 / keys.len() as f32, inst }).collect()
}

/// Notes with the looseness, the levels and the tone of a recording, at `bpm`.
pub(crate) fn perform(notes: &[Written], bpm: f32) -> Vec<f32> {
    let beat = 60.0 / bpm;
    let mut out = vec![];
    let mut luck = Luck(7);
    for n in notes {
        let at = (0.1 + n.at * beat + n.inst.looseness() * luck.either() - n.inst.attack()).max(0.0);
        let held = (n.len * beat * n.inst.length()).max(0.05);
        let x = play(n.inst, n.key, held, (n.vel * (1.0 + 0.07 * luck.either())).min(1.0), luck.next() >> 20);
        tone::place(&mut out, at, &tone::shape(x, |_| n.vel.powf(1.5)));
    }
    let (mut body, pole) = (0.0, 1.0 - (-TAU * 2_000.0 / RATE as f32).exp());
    for v in &mut out {
        body += pole * (*v - body);
        *v += 0.9 * (*v - body);
    }
    out
}

/// One file per instrument of the levels: a scale, a breath, and a phrase in its own manner. Mono and dry.
#[test]
#[ignore = "writes one WAV per instrument into MUSIC_OUT"]
fn gallery() {
    let dir = std::env::var("MUSIC_OUT").unwrap_or_else(|_| std::env::temp_dir().to_string_lossy().into());
    for inst in Inst::ALL {
        let Some((bpm, meter, bars, line)) = phrase(inst) else { continue };
        let mut piece = Piece::new(Music::Explore, bpm, meter);
        let layer = piece.layer(Layer::new("gallery", 0.0));
        piece.section("phrase", &vec!["C"; bars as usize].join(" | ")).on(layer).line(inst, 0.72, 0, line);
        let mut x = perform(&scale(inst), 110.0);
        x.extend(vec![0.0; RATE as usize / 2]);
        x.extend(perform(&piece.layers[layer].notes, bpm));
        let gain = 10f32.powf((-20.0 - loudness(x.clone())) / 20.0).min(0.9 / x.iter().fold(0.0f32, |m, v| m.max(v.abs())));
        let bytes = x.len() as u32 * 2;
        let mut wav = b"RIFF".to_vec();
        wav.extend((36 + bytes).to_le_bytes());
        wav.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
        wav.extend([RATE, RATE * 2].map(u32::to_le_bytes).concat());
        wav.extend(b"\x02\0\x10\0data");
        wav.extend(bytes.to_le_bytes());
        wav.extend(x.iter().flat_map(|v| ((v * gain * 32_767.0) as i16).to_le_bytes()));
        std::fs::write(format!("{dir}/{:02}_{}.wav", inst as usize, format!("{inst:?}").to_lowercase()), wav).unwrap();
    }
}
// TEMP
#[test]
#[ignore]
fn probe() {
    let dir = std::env::var("PROBE").unwrap();
    let only = std::env::var("ONLY").unwrap_or_default();
    for inst in &Inst::ALL {
        if !only.is_empty() && !only.split(',').any(|o| o == format!("{inst:?}")) { continue; }
        let h = inst.habits();
        let mut keys: Vec<u8> = if h.drum { (h.range.0..=h.range.1).collect() } else { let mut k = vec![h.range.0, h.range.1]; k.extend(h.reference); k };
        keys.sort(); keys.dedup();
        for key in keys { for vel in [35, 70, 95] {
            let x = play(*inst, key, 1.5, vel as f32 / 100.0, 5);
            std::fs::write(format!("{dir}/{inst:?}_{key}_{vel}.f32"), x.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
        } }
    }
}
// TEMP
#[test]
#[ignore]
fn wolves() {
    for inst in pitched().filter(|i| std::env::var("ONLY").is_ok_and(|o| o.split(',').any(|o| o == format!("{i:?}")))) {
        let typical = inst.reference().iter().map(|&k| loudness(play(inst, k, 0.8, 0.7, 5))).sum::<f32>() / inst.reference().len() as f32;
        let row: Vec<String> = keys(inst, 1).into_iter().map(|k| { let x = play(inst, k, 0.8, 0.7, 5); let o = off_pitch(&x[RATE as usize / 5..RATE as usize * 9 / 10], hz(k as f32) * if inst == TubularBell { 2.0 } else { 1.0 }); format!("{k}:{:+.0}/{:+.0}", loudness(x) - typical, o) }).collect();
        println!("{inst:?} {}", row.join(" "));
    }
    for inst in Inst::ALL {
        let k = inst.reference()[0];
        println!("DYN {inst:?} {}", [0.2, 0.35, 0.5, 0.7, 0.95].map(|v| format!("{:.1}", loudness(play(inst, k, 0.8, v, 5)))).join(" "));
    }
}
