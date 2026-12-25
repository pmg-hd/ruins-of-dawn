//! Compression of the recordings. Slots of 512 samples go through a lapped cosine transform, long or split in four around attacks; every
//! band is rounded as coarsely as the ear allows, and an adaptive range coder packs the numbers with what already sounds as context.
//! The decoder runs in the audio callback: it owns all its memory and copes with damaged data.
use super::bank::Cell;
use std::{f32::consts::PI, sync::LazyLock};

pub const LONG: usize = 512;
const SHORT: usize = LONG / 4;
/// Bands in transform lines; short transforms use every fourth of the edges that they share.
const EDGES: [usize; 24] =
    [0, 4, 8, 12, 16, 20, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 384, 448, 512];
const SHORT_EDGES: [usize; 11] = [0, 4, 8, 12, 16, 24, 32, 48, 64, 96, 128];
const BANDS: usize = EDGES.len() - 1;
fn edges(len: usize) -> &'static [usize] {
    if len == LONG { &EDGES } else { &SHORT_EDGES }
}
/// Rounding steps are 1.5 dB apart.
fn step(index: i32) -> f32 {
    (index as f32 * -0.172_694).exp()
}
/// The first window opens quickly, over a few samples of silence that the reader skips.
const HEAD: usize = SHORT / 2;
/// Contexts for the size of a line.
const SURROUNDINGS: usize = 14;

// ---------- Transform ----------

#[derive(Clone, Copy, Default)]
struct Complex(f32, f32);
impl std::ops::Mul for Complex {
    type Output = Self;
    fn mul(self, b: Self) -> Self {
        Self(self.0 * b.0 - self.1 * b.1, self.0 * b.1 + self.1 * b.0)
    }
}

struct Tables {
    /// Rotations before and after the Fourier transform, for the long and the short size.
    turn: [Vec<Complex>; 2],
    /// Roots of unity for the largest transform.
    roots: Vec<Complex>,
    /// Rising half of the window, for long and short overlaps.
    rise: [Vec<f32>; 2],
}
static TABLES: LazyLock<Tables> = LazyLock::new(|| {
    let point = |angle: f64| Complex(angle.cos() as f32, angle.sin() as f32);
    const TAU: f64 = std::f64::consts::TAU;
    Tables {
        turn: [LONG, SHORT].map(|m| (0..m / 2).map(|n| point(-TAU * (8 * n + 1) as f64 / (16 * m) as f64)).collect()),
        roots: (0..LONG / 4).map(|n| point(-TAU * n as f64 / (LONG / 2) as f64)).collect(),
        rise: [LONG, SHORT].map(|m| (0..m).map(|n| (PI / 2.0 * (PI * (n as f32 + 0.5) / (2 * m) as f32).sin().powi(2)).sin()).collect()),
    }
});
/// Builds the tables ahead of the audio callback.
pub fn warm_up() {
    LazyLock::force(&TABLES);
}

/// In-place Fourier transform of a power of two.
fn fourier(z: &mut [Complex], roots: &[Complex]) {
    let n = z.len();
    let shift = usize::BITS - n.trailing_zeros();
    for i in 0..n {
        let j = i.reverse_bits() >> shift;
        if i < j {
            z.swap(i, j);
        }
    }
    for pair in z.chunks_exact_mut(2) {
        let (a, b) = (pair[0], pair[1]);
        (pair[0], pair[1]) = (Complex(a.0 + b.0, a.1 + b.1), Complex(a.0 - b.0, a.1 - b.1));
    }
    let mut half = 2;
    while half < n {
        let stride = roots.len() / half;
        for group in z.chunks_exact_mut(2 * half) {
            let (low, high) = group.split_at_mut(half);
            for ((a, b), w) in low.iter_mut().zip(high).zip(roots.iter().step_by(stride)) {
                let t = *b * *w;
                (*a, *b) = (Complex(a.0 + t.0, a.1 + t.1), Complex(a.0 - t.0, a.1 - t.1));
            }
        }
        half *= 2;
    }
}

/// Cosine transform of type IV, which is its own inverse.
fn cosines(x: &mut [f32], t: &Tables) {
    let m = x.len();
    let turn = &t.turn[(m != LONG) as usize];
    let mut z = [Complex::default(); LONG / 2];
    let z = &mut z[..m / 2];
    for (n, z) in z.iter_mut().enumerate() {
        *z = Complex(x[2 * n], x[m - 1 - 2 * n]) * turn[n];
    }
    fourier(z, &t.roots);
    let scale = (2.0 / m as f32).sqrt();
    for (k, z) in z.iter().enumerate() {
        let c = *z * turn[k];
        (x[2 * k], x[m - 1 - 2 * k]) = (c.0 * scale, -c.1 * scale);
    }
}

/// Shapes the block of `2 * m` around a segment, whose neighbours overlap it by `left` and `right`.
fn window(x: &mut [f32], t: &Tables, left: usize, right: usize) {
    let m = x.len() / 2;
    let mut slope = |overlap: usize, at: &dyn Fn(usize) -> usize| {
        let start = (m - overlap) / 2;
        (0..start).for_each(|i| x[at(i)] = 0.0);
        t.rise[(overlap != LONG) as usize].iter().enumerate().for_each(|(i, w)| x[at(start + i)] *= w);
    };
    slope(left, &|i| i);
    slope(right, &|i| 2 * m - 1 - i);
}

// ---------- Range coder with adaptive bits ----------

/// Chance of a zero, in 1/65536, learnt on the way.
type Chance = u16;
const EVEN: Chance = 1 << 15;
const PACE: u32 = 5;

/// What the coder has learnt about a recording.
#[derive(Clone)]
struct Habits {
    split: [Chance; 2],
    kind: [[Chance; 2]; 3],
    same: [Chance; 3],
    sign: Chance,
    more: [Chance; 12],
    zero: [Chance; SURROUNDINGS],
    one: [Chance; SURROUNDINGS],
    big: [Chance; SURROUNDINGS],
}
impl Habits {
    fn new() -> Self {
        Self {
            split: [EVEN; 2],
            kind: [[EVEN; 2]; 3],
            same: [EVEN; 3],
            sign: EVEN,
            more: [EVEN; 12],
            zero: [EVEN; SURROUNDINGS],
            one: [EVEN; SURROUNDINGS],
            big: [EVEN; SURROUNDINGS],
        }
    }
}

/// Reads or writes a bit. The same walk through the data serves the decoder and the encoder.
trait Bits {
    fn bit(&mut self, chance: &mut Chance, bit: bool) -> bool;
    fn even(&mut self, bit: bool) -> bool {
        let mut chance = EVEN;
        self.bit(&mut chance, bit)
    }
    /// A signed number near zero.
    fn delta(&mut self, h: &mut Habits, value: i32, context: usize) -> i32 {
        if !self.bit(&mut h.same[context], value != 0) {
            return 0;
        }
        let negative = self.bit(&mut h.sign, value < 0);
        let mut size = 1;
        while size < 80 && self.bit(&mut h.more[(size as usize - 1).min(11)], value.abs() > size) {
            size += 1;
        }
        if negative { -size } else { size }
    }
    /// A rounded line of the spectrum; `near` tells how large its neighbours are.
    fn line(&mut self, h: &mut Habits, value: i32, near: usize) -> i32 {
        if !self.bit(&mut h.zero[near], value != 0) {
            return 0;
        }
        let mut size = 1;
        if self.bit(&mut h.one[near], value.abs() > 1) {
            size = 2;
            while size < 18 && self.bit(&mut h.big[near], value.abs() > size) {
                size += 1;
            }
            if size == 18 {
                // The rest in as many bits as it needs.
                let rest = (value.abs() - 18).max(0) + 1;
                let mut width = 0;
                while width < 15 && self.even(rest >> (width + 1) > 0) {
                    width += 1;
                }
                let low = (0..width).rev().fold(1, |n, i| n << 1 | self.even(rest >> i & 1 != 0) as i32);
                size += low - 1;
            }
        }
        if self.even(value < 0) { -size } else { size }
    }
}

struct Decoder<'a> {
    blob: &'a [u8],
    at: &'a mut usize,
    range: &'a mut u32,
    code: &'a mut u32,
}
impl Bits for Decoder<'_> {
    #[inline]
    fn bit(&mut self, chance: &mut Chance, _: bool) -> bool {
        let bound = (*self.range >> 16) * *chance as u32;
        let one = *self.code >= bound;
        if one {
            *self.code -= bound;
            *self.range -= bound;
            *chance -= *chance >> PACE;
        } else {
            *self.range = bound;
            *chance += (0xFFFF - *chance) >> PACE;
        }
        while *self.range < 1 << 24 {
            *self.range <<= 8;
            *self.code = *self.code << 8 | self.blob.get(*self.at).copied().unwrap_or(0) as u32;
            *self.at += 1;
        }
        // Chances stay away from 0 and 1, so that the range never collapses.
        *chance = (*chance).clamp(96, 0xFFFF - 96);
        one
    }
}

// ---------- Slots ----------

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Empty,
    Lines,
    /// Only its level is kept: nobody can tell one hiss from another.
    Hiss,
}

/// What a slot leaves for the next one.
#[derive(Clone)]
struct Memory {
    habits: Habits,
    kinds: [Kind; BANDS],
    steps: [i32; BANDS],
    /// Levels of the lines of the last transform, and its length.
    lines: [f32; LONG + 2],
    len: usize,
    seed: u32,
}
impl Memory {
    fn new() -> Self {
        Self { habits: Habits::new(), kinds: [Kind::Empty; BANDS], steps: [30; BANDS], lines: [0.0; LONG + 2], len: LONG, seed: 1 }
    }

    /// Codes one transform. `plan` has the kind and the step of each band and `x` the lines; the decoder ignores what they hold and fills
    /// `x` in, the encoder gets back what the decoder will hear.
    fn transform(&mut self, bits: &mut impl Bits, plan: &[(Kind, i32); BANDS], x: &mut [f32]) {
        let len = x.len();
        if self.len != len {
            // Another resolution: the neighbours in time say nothing.
            (self.len, self.lines, self.kinds) = (len, [0.0; LONG + 2], [Kind::Empty; BANDS]);
        }
        let mut last = 30;
        // Levels of the two lines below.
        let mut below = [0.0f32; 2];
        for (b, edge) in edges(len).windows(2).enumerate() {
            let (from, to) = (edge[0], edge[1]);
            let was = self.kinds[b] as usize;
            let chances = &mut self.habits.kind[was];
            let kind = if !bits.bit(&mut chances[0], plan[b].0 != Kind::Empty) {
                Kind::Empty
            } else if !bits.bit(&mut chances[1], plan[b].0 != Kind::Lines) {
                Kind::Lines
            } else {
                Kind::Hiss
            };
            self.kinds[b] = kind;
            if kind == Kind::Empty {
                x[from..to].fill(0.0);
                self.lines[from + 1..to + 1].fill(0.0);
                below = [0.0; 2];
                continue;
            }
            let guess = if was == kind as usize { self.steps[b] } else { last };
            let index = guess + bits.delta(&mut self.habits, plan[b].1 - guess, was);
            (self.steps[b], last) = (index, index);
            let step = step(index);
            let mut next = [0.0f32; LONG / 4 + 1];
            for i in from..to {
                let value = if kind == Kind::Hiss {
                    self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    let hiss = (self.seed >> 16) as f32 / 32_768.0 - 1.0;
                    hiss * step * 1.732
                } else {
                    // `lines` is shifted by one, so `i` is the line below in the last transform and `i + 2` the one above.
                    let around = self.lines[i] + 2.0 * self.lines[i + 1] + self.lines[i + 2];
                    let near = (around + 2.0 * below[0] + below[1]) / step;
                    let wanted = x[i] / step;
                    let size = wanted.abs() + 0.38;
                    let q = bits.line(&mut self.habits, if wanted < 0.0 { -(size as i32) } else { size as i32 }, surroundings(near));
                    q as f32 * step
                };
                x[i] = value;
                below = [value.abs(), below[0]];
                next[i - from] = value.abs();
            }
            // The line above this band still needs the old levels, except the one that they share.
            self.lines[from + 1..to + 1].copy_from_slice(&next[..to - from]);
        }
    }
}

/// Level of the neighbourhood, in steps, as a context.
#[inline]
fn surroundings(near: f32) -> usize {
    const LIMITS: [f32; SURROUNDINGS - 1] = [0.5, 1.5, 2.5, 3.5, 5.0, 7.0, 10.0, 14.0, 20.0, 30.0, 45.0, 70.0, 120.0];
    LIMITS.iter().take_while(|&&l| near > l).count()
}

/// Decodes a recording from beginning to end, in pieces of any size.
#[derive(Clone)]
pub struct Reader {
    at: usize,
    range: u32,
    code: u32,
    left: usize,
    /// Samples of `ready` already handed out.
    used: usize,
    /// Which slots are split: the last, this one and the next.
    split: [bool; 3],
    memory: Memory,
    /// The first half is finished, the second waits for the next slot.
    ready: [f32; 2 * LONG],
}
impl Reader {
    pub fn new(cell: &Cell) -> Self {
        Self {
            at: cell.at as usize,
            range: 0,
            code: 0,
            left: cell.len as usize,
            used: LONG,
            split: [true; 3],
            memory: Memory::new(),
            ready: [0.0; 2 * LONG],
        }
    }
    pub fn done(&self) -> bool {
        self.left == 0
    }

    /// Fills `out`, with silence after the end.
    pub fn read(&mut self, blob: &[u8], out: &mut [f32]) {
        let mut at = 0;
        while at < out.len() {
            if self.left == 0 {
                out[at..].fill(0.0);
                return;
            }
            if self.used == LONG {
                let first = self.range == 0;
                self.slot(blob);
                self.used = if first { LONG / 2 + HEAD } else { 0 };
            }
            let n = (out.len() - at).min(LONG - self.used).min(self.left);
            out[at..at + n].copy_from_slice(&self.ready[self.used..][..n]);
            (at, self.used, self.left) = (at + n, self.used + n, self.left - n);
        }
    }

    fn slot(&mut self, blob: &[u8]) {
        let first = self.range == 0;
        if first {
            self.range = u32::MAX;
            self.code = (0..4).fold(0, |c, i| c << 8 | blob.get(self.at + i).copied().unwrap_or(0) as u32);
            self.at += 4;
        }
        let mut bits = Decoder { blob, at: &mut self.at, range: &mut self.range, code: &mut self.code };
        let habits = &mut self.memory.habits;
        let now = if first { bits.bit(&mut habits.split[0], false) } else { self.split[2] };
        let next = bits.bit(&mut habits.split[now as usize], false);
        self.split = [self.split[1], now, next];
        self.ready.copy_within(LONG.., 0);
        self.ready[LONG..].fill(0.0);
        let t = &*TABLES;
        let plan = [(Kind::Empty, 0); BANDS];
        let mut x = [0.0f32; LONG];
        let overlap = |split: bool| if split || now { SHORT } else { LONG };
        let (m, parts) = if now { (SHORT, 4) } else { (LONG, 1) };
        for p in 0..parts {
            let x = &mut x[..m];
            self.memory.transform(&mut bits, &plan, x);
            if x.iter().all(|&v| v == 0.0) {
                continue;
            }
            cosines(x, t);
            let (left, right) = (if p == 0 { overlap(self.split[0]) } else { SHORT }, if p == parts - 1 { overlap(next) } else { SHORT });
            // Unfold: each quarter of the block is a half of the lines, mirrored or turned over.
            let mut block = [0.0f32; 2 * LONG];
            let block = &mut block[..2 * m];
            let half = m / 2;
            for i in 0..half {
                block[i] = x[half + i];
                block[m - 1 - i] = -x[half + i];
                block[m + i] = -x[half - 1 - i];
                block[2 * m - 1 - i] = -x[half - 1 - i];
            }
            window(block, t, left, right);
            // The block around segment `p` starts half a segment early.
            let start = LONG / 2 + p * m - half;
            self.ready[start..start + 2 * m].iter_mut().zip(block).for_each(|(out, x)| *out += *x);
        }
    }
}

/// Writes recordings. Only the recording tools and the tests need it.
#[cfg(test)]
pub mod encode {
    use super::*;

    /// How careful to be.
    #[derive(Clone, Copy, Debug)]
    pub struct Care {
        /// Noise under the music in each band, in dB.
        pub below: f32,
        /// Level per line that nobody hears any more.
        pub quiet: f32,
        /// Samples per second.
        pub hz: f32,
    }

    #[derive(Default)]
    struct Encoder {
        low: u64,
        range: u32,
        pending: u64,
        cache: u8,
        bytes: Vec<u8>,
        started: bool,
    }
    impl Encoder {
        fn shift(&mut self) {
            if self.low < 0xFF00_0000 || self.low > 0xFFFF_FFFF {
                let carry = (self.low >> 32) as u8;
                if self.started {
                    self.bytes.push(self.cache.wrapping_add(carry));
                }
                (0..self.pending).for_each(|_| self.bytes.push(0xFFu8.wrapping_add(carry)));
                (self.pending, self.started, self.cache) = (0, true, (self.low >> 24) as u8);
            } else {
                self.pending += 1;
            }
            self.low = (self.low & 0x00FF_FFFF) << 8;
        }
    }
    impl Bits for Encoder {
        fn bit(&mut self, chance: &mut Chance, bit: bool) -> bool {
            let bound = (self.range >> 16) * *chance as u32;
            if bit {
                self.low += bound as u64;
                self.range -= bound;
                *chance -= *chance >> PACE;
            } else {
                self.range = bound;
                *chance += (0xFFFF - *chance) >> PACE;
            }
            while self.range < 1 << 24 {
                self.range <<= 8;
                self.shift();
            }
            *chance = (*chance).clamp(96, 0xFFFF - 96);
            bit
        }
    }

    pub fn encode(x: &[f32], care: Care) -> Vec<u8> {
        let t = &*TABLES;
        let at = |i: isize| usize::try_from(i - HEAD as isize).ok().and_then(|i| x.get(i)).copied().unwrap_or(0.0);
        // The last half of each slot is only finished by the next one.
        let slots = (x.len() + HEAD + LONG / 2).div_ceil(LONG);
        let split: Vec<bool> = (0..=slots).map(|s| attack(&at, s)).collect();
        let mut out = Encoder { range: u32::MAX, ..Encoder::default() };
        let mut memory = Memory::new();
        out.bit(&mut memory.habits.split[0], split[0]);
        for s in 0..slots {
            let (now, next) = (split[s], split[s + 1]);
            out.bit(&mut memory.habits.split[now as usize], next);
            let overlap = |other: bool| if other || now { SHORT } else { LONG };
            let (m, parts) = if now { (SHORT, 4) } else { (LONG, 1) };
            for p in 0..parts {
                let before = s == 0 || split[s - 1];
                let (left, right) = (if p == 0 { overlap(before) } else { SHORT }, if p == parts - 1 { overlap(next) } else { SHORT });
                let start = (s * LONG + p * m) as isize - (m / 2) as isize;
                let mut w: Vec<f32> = (0..2 * m).map(|i| at(start + i as isize)).collect();
                window(&mut w, t, left, right);
                let h = m / 2;
                let mut lines: Vec<f32> =
                    (0..m).map(|i| if i < h { -w[3 * h - 1 - i] - w[3 * h + i] } else { w[i - h] - w[3 * h - 1 - i] }).collect();
                cosines(&mut lines, t);
                memory.transform(&mut out, &plan(&lines, care), &mut lines);
            }
        }
        (0..5).for_each(|_| out.shift());
        out.bytes
    }

    /// A sudden rise inside the slot: the noise of a long transform would be heard before it.
    fn attack(at: &impl Fn(isize) -> f32, slot: usize) -> bool {
        const PART: isize = SHORT as isize / 2;
        // Differences weigh the treble, where attacks show.
        let power = |i: isize| (0..PART).map(|k| (at(i + k) - at(i + k - 1)).powi(2)).sum::<f32>();
        let start = (slot * LONG) as isize - PART;
        (0..10).any(|p| {
            let i = start + p * PART;
            let before = (1..=6).map(|k| power(i - k * PART)).fold(0.0, f32::max);
            power(i) > 6.0 * before + 1e-7
        })
    }

    /// Kind and step of each band, after what the louder bands around it hide.
    fn plan(x: &[f32], care: Care) -> [(Kind, i32); BANDS] {
        let edges = edges(x.len());
        let count = edges.len() - 1;
        let bark = |i: usize| {
            let khz = i as f32 / x.len() as f32 * care.hz / 2_000.0;
            13.0 * (0.76 * khz).atan() + 3.5 * (khz / 7.5).powi(2).atan()
        };
        let place: Vec<f32> = edges.windows(2).map(|e| bark((e[0] + e[1]) / 2)).collect();
        let power: Vec<f32> = edges.windows(2).map(|e| x[e[0]..e[1]].iter().map(|v| v * v).sum::<f32>() / (e[1] - e[0]) as f32).collect();
        std::array::from_fn(|b| {
            if b >= count {
                return (Kind::Empty, 0);
            }
            let hidden = |j: usize| {
                let far = place[b] - place[j];
                power[j] * 10f32.powf(-(care.below + if far > 0.0 { 11.0 * far } else { -27.0 * far }) / 10.0)
            };
            let noise = (0..count).map(hidden).fold(care.quiet * care.quiet, f32::max);
            let lines = &x[edges[b]..edges[b + 1]];
            // Hiss has lines of all sizes, a tone has a few large ones.
            let flat = (lines.iter().map(|v| (v * v + 1e-20).ln()).sum::<f32>() / lines.len() as f32).exp() / (power[b] + 1e-20);
            let khz = edges[b] as f32 / x.len() as f32 * care.hz / 2_000.0;
            if power[b] < 2.0 * noise {
                (Kind::Empty, 0)
            } else if khz > 4.5 && lines.len() >= 16 && flat > 0.17 {
                (Kind::Hiss, (power[b].sqrt().ln() / -0.172_694).round() as i32)
            } else {
                (Kind::Lines, ((12.0 * noise).sqrt().ln() / -0.172_694).round() as i32)
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::encode::{Care, encode};
    use super::*;
    use crate::music::bank::Rate;

    #[test]
    fn keeps_the_sound() {
        let hz = |f: f32, n: usize| (std::f32::consts::TAU * f * n as f32 / 24_000.0).sin();
        // Two struck chords.
        let chord = |n: usize| (hz(220.0, n) + 0.6 * hz(277.0, n) + 0.3 * hz(2_330.0, n)) * 0.4 * (-((n % 12_000) as f32) / 4_000.0).exp();
        let x: Vec<f32> = (0..24_100).map(chord).collect();
        let bytes = encode(&x, Care { below: 22.0, quiet: 1e-4, hz: 24_000.0 });
        let bits = bytes.len() as f32 * 8.0 / x.len() as f32;
        let mut reader = Reader::new(&Cell { at: 0, len: x.len() as u32, rate: Rate::Mid, gain: 1.0 });
        let mut back = vec![0.0; x.len() + 100];
        // Any length per call gives the same samples.
        let (head, tail) = back.split_at_mut(777);
        reader.read(&bytes, head);
        tail.chunks_mut(LONG + 13).for_each(|c| reader.read(&bytes, c));
        assert!(reader.done() && back[x.len()..].iter().all(|&v| v == 0.0));
        let power = |x: &mut dyn Iterator<Item = f32>| x.map(|v| v * v).sum::<f32>();
        let ratio = 10.0 * (power(&mut x.iter().copied()) / power(&mut x.iter().zip(&back).map(|(a, b)| a - b))).log10();
        assert!(ratio > 20.0 && bits < 1.5, "{ratio} dB, {bits} bits");
        // Damaged data may sound wrong, but never breaks the game.
        let junk: Vec<u8> = (0..500u32).map(|i| (i * i * 7) as u8).collect();
        reader = Reader::new(&Cell { at: 300, len: 60_000, rate: Rate::Mid, gain: 1.0 });
        reader.read(&junk, &mut vec![0.0; 60_000]);
    }

    #[test]
    fn transform_is_its_own_inverse() {
        for m in [LONG, SHORT] {
            let x: Vec<f32> = (0..m).map(|i| ((i * i) as f32 * 0.37).sin()).collect();
            let wave = |n: usize, k: usize| (std::f64::consts::PI / m as f64 * (n as f64 + 0.5) * (k as f64 + 0.5)).cos() as f32;
            let slow = |k: usize| (0..m).map(|n| x[n] * wave(n, k)).sum::<f32>() * (2.0 / m as f32).sqrt();
            let mut y = x.clone();
            cosines(&mut y, &TABLES);
            let worst = (0..m).step_by(7).map(|k| (y[k] - slow(k)).abs()).fold(0.0, f32::max);
            assert!(worst < 1e-3, "{m}: {worst}");
            cosines(&mut y, &TABLES);
            assert!(x.iter().zip(&y).all(|(a, b)| (a - b).abs() < 1e-4));
        }
    }
}
