//! Oscillators, noise and filters for the instruments whose expression needs several movements at once. In a Tono graph a frequency or a level
//! follows a single modulator; here a bend into the note, a late vibrato and a sigh at the end act on the same pitch, and every partial passes
//! the resonances of the body while it moves.
//!
//! Curves are functions of the time in seconds. They are read once per `STEP` samples and run straight in between.
use super::{Luck, RATE};
use std::f32::consts::PI;

const STEP: usize = 48;
const TICK: f32 = STEP as f32 / RATE as f32;

/// Partials fade out between these frequencies. Recordings keep less than that, and nothing folds back.
const EDGE: f32 = 12_000.0;
const END: f32 = 15_000.0;

/// As many harmonics as there is room for.
pub const ALL: usize = usize::MAX;

fn samples(secs: f32) -> usize {
    (secs * RATE as f32) as usize
}

/// Sine of `x` turns, for `x` above 0. Accurate to -105 dB and simple enough for the compiler to vectorise.
#[inline(always)]
fn sine(x: f32) -> f32 {
    let y = x - (x as i32) as f32 - 0.5;
    let y = if y > 0.25 {
        0.5 - y
    } else if y < -0.25 {
        -0.5 - y
    } else {
        y
    };
    let z = 2.0 * PI * y;
    let s = z * z;
    -z * (1.0 + s * (-1.0 / 6.0 + s * (1.0 / 120.0 + s * (-1.0 / 5_040.0 + s / 362_880.0))))
}

/// Adds one step of a sine whose level runs from `from` to `to`.
fn add(out: &mut [f32], turn: f64, hz: f32, from: f32, to: f32) {
    let (turn, rate, slope) = (turn.fract() as f32, hz / RATE as f32, (to - from) / STEP as f32);
    for (i, o) in out.iter_mut().enumerate() {
        let i = i as f32;
        *o += sine(turn + rate * i) * (from + slope * i);
    }
}

fn guard(hz: f32) -> f32 {
    ((END - hz) / (END - EDGE)).clamp(0.0, 1.0)
}

pub fn cents(c: f32) -> f32 {
    (c / 1_200.0).exp2()
}
pub fn db(x: f32) -> f32 {
    10f32.powf(x / 20.0)
}

/// Smooth random curve between -1 and 1 that turns about once per unit of `x`. Each seed gives another one.
pub fn drift(seed: u64, x: f32) -> f32 {
    let at = |i: f32| Luck(seed.wrapping_mul(0x9E6D).wrapping_add(i as i64 as u64)).either();
    let (i, f) = (x.floor(), x - x.floor());
    let s = f * f * (3.0 - 2.0 * f);
    at(i) + (at(i + 1.0) - at(i)) * s
}

/// From 0 to 1 in `secs`, without corners.
pub fn rise(t: f32, secs: f32) -> f32 {
    let x = (t / secs).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Falls by 60 dB in `secs`.
pub fn fade(t: f32, secs: f32) -> f32 {
    (-6.908 * t / secs).exp()
}

/// The first `count` harmonics of one moving pitch. `hz` is the fundamental; `level(t, n, hz)` the level of harmonic `n`, which is at `hz` now.
/// Where in their turn they start depends on `seed`: in step they would add up to a needle once per period.
pub fn harmonics(secs: f32, count: usize, seed: u64, hz: impl Fn(f32) -> f32, level: impl Fn(f32, f32, f32) -> f32) -> Vec<f32> {
    let mut out = vec![0.0; samples(secs)];
    let steps = out.len().div_ceil(STEP);
    let pitch: Vec<f32> = (0..=steps).map(|i| hz(i as f32 * TICK)).collect();
    let mut turns = vec![0.0f64; steps + 1];
    for i in 0..steps {
        turns[i + 1] = turns[i] + pitch[i] as f64 * TICK as f64;
    }
    let lowest = pitch.iter().copied().fold(f32::MAX, f32::min);
    for n in (1..=count).map(|n| n as f32).take_while(|n| n * lowest < END) {
        let start = 1.0 + 0.22 * Luck(seed ^ n as u64).either() as f64;
        let (mut from, mut most) = (0.0f32, 0.0f32);
        for (i, chunk) in out.chunks_mut(STEP).enumerate() {
            let f = pitch[i + 1] * n;
            let to = level((i + 1) as f32 * TICK, n, f) * guard(f);
            if from.abs().max(to.abs()) > 1e-6 {
                add(chunk, start + turns[i] * n as f64, pitch[i] * n, from, to);
            }
            from = to;
            most = most.max(to.abs());
        }
        // What is left above is no longer heard.
        if most < 4e-5 && n * lowest > 4_000.0 {
            break;
        }
    }
    out
}

/// A part of a sound that rings by itself.
#[derive(Clone, Copy, Debug)]
pub struct Partial {
    pub hz: f32,
    pub level: f32,
    /// Seconds to fall by 60 dB.
    pub secs: f32,
    /// Seconds until it has opened; 0 for what is there at once.
    pub bloom: f32,
}
pub fn partial(hz: f32, level: f32, secs: f32) -> Partial {
    Partial { hz, level, secs, bloom: 0.0 }
}

/// Struck and plucked bodies: free partials that share a pitch bend, in cents. From `held` on a hand or a felt stops them within `stop` seconds.
pub fn ring(secs: f32, partials: &[Partial], bend: impl Fn(f32) -> f32, (held, stop): (f32, f32)) -> Vec<f32> {
    let mut out = vec![0.0; samples(secs)];
    let steps = out.len().div_ceil(STEP);
    let speed: Vec<f32> = (0..steps).map(|i| cents(bend(i as f32 * TICK))).collect();
    let mut clock = vec![0.0f64; steps];
    for i in 1..steps {
        clock[i] = clock[i - 1] + speed[i - 1] as f64 * TICK as f64;
    }
    for p in partials.iter().filter(|p| p.hz < END) {
        let level = |i: usize| {
            let t = i as f32 * TICK;
            let open = if p.bloom > 0.0 { 1.0 - (-t / p.bloom).exp() } else { 1.0 };
            p.level * guard(p.hz) * open * fade(t, p.secs) * fade((t - held).max(0.0), stop)
        };
        let mut from = level(0);
        for (i, chunk) in out.chunks_mut(STEP).enumerate() {
            let to = level(i + 1);
            if from.abs().max(to.abs()) < 1e-6 && i as f32 * TICK >= 4.0 * p.bloom {
                break;
            }
            add(chunk, clock[i] * p.hz as f64, p.hz * speed[i], from, to);
            from = to;
        }
    }
    out
}

/// White noise of average level 1.
pub fn hiss(secs: f32, luck: &mut Luck) -> Vec<f32> {
    let mut luck = Luck(luck.next());
    (0..samples(secs)).map(|_| luck.either() * 1.732).collect()
}

/// Single grains, `density(t)` per second, of random height.
pub fn grains(secs: f32, luck: &mut Luck, density: impl Fn(f32) -> f32) -> Vec<f32> {
    let mut luck = Luck(luck.next());
    let grain = |i: usize| if luck.unit() * (RATE as f32) < density(i as f32 / RATE as f32) { luck.either() } else { 0.0 };
    (0..samples(secs)).map(grain).collect()
}

#[derive(Clone, Copy, PartialEq)]
enum Pass {
    Low,
    Band,
    High,
}

/// State-variable filter, whose cutoff may move freely.
fn filter(x: &[f32], pass: Pass, q: f32, hz: impl Fn(f32) -> f32) -> Vec<f32> {
    let (mut a, mut b, k) = (0.0f32, 0.0f32, 1.0 / q);
    let mut out = Vec::with_capacity(x.len());
    for (i, chunk) in x.chunks(STEP).enumerate() {
        let g = (PI * hz(i as f32 * TICK).clamp(20.0, 20_000.0) / RATE as f32).tan();
        let d = 1.0 / (1.0 + g * (g + k));
        for &x in chunk {
            let band = d * (a + g * (x - b));
            let low = b + g * band;
            (a, b) = (2.0 * band - a, 2.0 * low - b);
            out.push(match pass {
                Pass::Low => low,
                Pass::Band => k * band,
                Pass::High => x - k * band - low,
            });
        }
    }
    out
}
pub fn low(x: &[f32], q: f32, hz: impl Fn(f32) -> f32) -> Vec<f32> {
    filter(x, Pass::Low, q, hz)
}
pub fn high(x: &[f32], q: f32, hz: impl Fn(f32) -> f32) -> Vec<f32> {
    filter(x, Pass::High, q, hz)
}
/// The frequency itself passes at its own level.
pub fn band(x: &[f32], q: f32, hz: impl Fn(f32) -> f32) -> Vec<f32> {
    filter(x, Pass::Band, q, hz)
}

/// Multiplies by a curve that is read at every sample.
pub fn shape(mut x: Vec<f32>, level: impl Fn(f32) -> f32) -> Vec<f32> {
    for (i, x) in x.iter_mut().enumerate() {
        *x *= level(i as f32 / RATE as f32);
    }
    x
}

/// A short noise around `hz`: nails, sticks, keys.
pub fn click(secs: f32, luck: &mut Luck, hz: f32, q: f32, length: f32, level: f32) -> Vec<f32> {
    let x = hiss(secs.min(length * 1.5), luck);
    shape(band(&x, q, |_| hz), |t| level * rise(t, 0.0006) * fade(t, length))
}

/// Mixes sounds that start together.
pub fn sum(parts: impl IntoIterator<Item = Vec<f32>>) -> Vec<f32> {
    let mut parts = parts.into_iter();
    let mut out = parts.next().unwrap_or_default();
    for part in parts {
        place(&mut out, 0.0, &part);
    }
    out
}

/// Adds a sound `at` seconds into another, which grows if it has to.
pub fn place(out: &mut Vec<f32>, at: f32, x: &[f32]) {
    let at = samples(at);
    out.resize(out.len().max(at + x.len()), 0.0);
    for (o, x) in out[at..].iter_mut().zip(x) {
        *o += x;
    }
}

/// Resonances of a box, a bell or a mouth, as seen by the partials that pass through it.
pub struct Body {
    /// `(hz, gain, q)`.
    pub peaks: &'static [(f32, f32, f32)],
    /// Gain between the peaks.
    pub floor: f32,
    /// Irregularity in dB: no two partials of a real box are equally loud.
    pub rough: f32,
    pub seed: u64,
}
impl Body {
    pub fn gain(&self, hz: f32) -> f32 {
        let power = self.peaks.iter().map(|&(f, gain, q)| resonance(hz, f, q) * gain * gain).sum::<f32>();
        (self.floor * self.floor + power).sqrt() * db(self.rough * drift(self.seed, 7.0 * hz.log2()))
    }
}

/// Power that a resonance at `f` lets through at `hz`.
pub fn resonance(hz: f32, f: f32, q: f32) -> f32 {
    1.0 / (1.0 + (q * (hz / f - f / hz)).powi(2))
}

/// What the hands and the breath do to one note, in pitch.
#[derive(Clone, Copy, Debug, Default)]
pub struct Expression {
    /// Where the pitch comes from, in cents, and how long it takes to arrive.
    pub from: f32,
    pub into: f32,
    /// Vibrato: times per second, cents to each side, when it starts and how long it grows.
    pub rate: f32,
    pub width: f32,
    pub after: f32,
    pub grow: f32,
    /// Slow wander to each side.
    pub drift: f32,
    /// Where the pitch goes after the end of the note.
    pub sigh: f32,
    pub held: f32,
    pub release: f32,
    pub seed: u64,
}
impl Expression {
    /// Vibrato alone, between -1 and 1. It also moves the level of most instruments.
    pub fn sway(&self, t: f32) -> f32 {
        let depth = rise(t - self.after, self.grow.max(0.01)) * (1.0 + 0.2 * drift(self.seed ^ 3, t * 2.0));
        depth * (std::f32::consts::TAU * (self.rate * (t - self.after) + 0.12 * drift(self.seed ^ 4, t * 1.7))).sin()
    }
    pub fn cents(&self, t: f32) -> f32 {
        let bend = self.from * (1.0 - rise(t, self.into.max(0.001)));
        let wander = self.drift * drift(self.seed ^ 5, t * 2.3 + 0.5);
        bend + self.width * self.sway(t) + wander + self.sigh * rise(t - self.held, self.release.max(0.01))
    }
}

/// How hard a player blows, bows or squeezes: 0 silence, about 1 the full tone.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pressure {
    pub attack: f32,
    /// Extra at the start, gone after a twentieth of a second.
    pub bite: f32,
    /// How much long notes grow towards their middle.
    pub swell: f32,
    /// Unsteadiness of lungs and arms.
    pub flutter: f32,
    /// How far the vibrato moves the level.
    pub sway: f32,
    pub held: f32,
    pub release: f32,
    pub seed: u64,
}
impl Pressure {
    pub fn at(&self, t: f32, sway: f32) -> f32 {
        let long = rise(self.held - 0.5, 1.0);
        let phrase = 1.0 - self.swell * long * (1.0 - (PI * (t / self.held).clamp(0.0, 1.0).powf(0.8)).sin());
        let start = rise(t, self.attack) * (1.0 + self.bite * (-t / 0.05).exp());
        start * phrase * (1.0 + self.flutter * drift(self.seed ^ 6, t * 8.0)) * (1.0 + self.sway * sway) * (1.0 - rise(t - self.held, self.release))
    }
}
