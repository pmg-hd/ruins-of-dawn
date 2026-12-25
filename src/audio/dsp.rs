//! Building blocks shared by the live mixer and the offline synthesis.
use std::f32::consts::{PI, TAU};

pub const RATE: f32 = 48_000.0;
/// Everything is mixed in blocks; envelopes and gains ramp linearly inside one.
pub const BLOCK: usize = 64;
pub type Frame2 = [f32; 2];
pub type Block = [Frame2; BLOCK];
pub const SILENCE: Block = [[0.0; 2]; BLOCK];
/// Keeps feedback loops out of the slow denormal range.
const DENORMAL_GUARD: f32 = 1e-18;

pub fn key_hz(key: f32) -> f32 {
    440.0 * ((key - 69.0) / 12.0).exp2()
}

pub fn cents(c: f32) -> f32 {
    (c / 1200.0).exp2()
}

/// Equal-power pan; -1 = left, 1 = right. Unity at the centre.
pub fn pan(p: f32) -> Frame2 {
    let a = (p.clamp(-1.0, 1.0) + 1.0) * PI / 4.0;
    [a.cos() * 1.414, a.sin() * 1.414]
}

/// Per-block smoothing factor of an exponential approach with time constant `secs`.
pub fn block_rate(secs: f32) -> f32 {
    1.0 - (-(BLOCK as f32) / (RATE * secs)).exp()
}

/// Deterministic xorshift generator.
#[derive(Clone)]
pub struct Rng(u32);
impl Rng {
    pub fn new(seed: u32) -> Self {
        Self(seed.wrapping_add(1).wrapping_mul(0x9E37_79B9) | 1)
    }
    pub fn bits(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }
    /// 0..1
    pub fn unit(&mut self) -> f32 {
        (self.bits() >> 8) as f32 / (1u32 << 24) as f32
    }
    /// -1..1
    pub fn signed(&mut self) -> f32 {
        self.unit() * 2.0 - 1.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
}

/// One-pole low-pass.
#[derive(Clone, Copy, Default)]
pub struct OnePole {
    y: f32,
}
impl OnePole {
    pub const ZERO: Self = Self { y: 0.0 };
    pub fn coef(hz: f32) -> f32 {
        1.0 - (-TAU * hz.min(RATE * 0.49) / RATE).exp()
    }
    #[inline]
    pub fn low(&mut self, x: f32, a: f32) -> f32 {
        self.y += a * (x - self.y);
        self.y
    }
}

/// State-variable filter (trapezoidal), stable while its frequency moves.
#[derive(Clone, Copy, Default)]
pub struct Svf {
    k: f32,
    a: [f32; 3],
    s: [f32; 2],
}
impl Svf {
    pub fn new(hz: f32, q: f32) -> Self {
        let mut f = Self::default();
        f.tune(hz, q);
        f
    }
    pub fn tune(&mut self, hz: f32, q: f32) {
        let g = (PI * hz.clamp(10.0, RATE * 0.45) / RATE).tan();
        self.k = 1.0 / q;
        let a1 = 1.0 / (1.0 + g * (g + self.k));
        self.a = [a1, g * a1, g * g * a1];
    }
    /// Returns (low, band, high); the band peaks at unity.
    #[inline]
    pub fn run(&mut self, x: f32) -> (f32, f32, f32) {
        let v3 = x - self.s[1];
        let v1 = self.a[0] * self.s[0] + self.a[1] * v3;
        let v2 = self.s[1] + self.a[1] * self.s[0] + self.a[2] * v3;
        self.s = [2.0 * v1 - self.s[0], 2.0 * v2 - self.s[1]];
        (v2, v1 * self.k, x - self.k * v1 - v2)
    }
}

/// Power-of-two ring buffer.
struct Line {
    buf: Box<[f32]>,
}
impl Line {
    fn new(min_len: usize) -> Self {
        Self { buf: vec![0.0; min_len.next_power_of_two()].into_boxed_slice() }
    }
    #[inline]
    fn write(&mut self, at: usize, x: f32) {
        let m = self.buf.len() - 1;
        self.buf[at & m] = x;
    }
    #[inline]
    fn read(&self, at: usize, delay: usize) -> f32 {
        self.buf[at.wrapping_sub(delay) & (self.buf.len() - 1)]
    }
    #[inline]
    fn read_frac(&self, at: usize, delay: f32) -> f32 {
        let i = delay as usize;
        let f = delay - i as f32;
        let (a, b) = (self.read(at, i), self.read(at, i + 1));
        a + (b - a) * f
    }
}

const LINES: usize = 8;
/// Mutually prime lengths, 37 to 100 ms: dense without audible periodicity.
const LINE_LEN: [f32; LINES] = [1789.0, 2131.0, 2557.0, 2909.0, 3319.0, 3733.0, 4241.0, 4787.0];
const DIFFUSER_LEN: [[usize; 3]; 2] = [[229, 347, 613], [251, 379, 577]];

/// The character of a room.
#[derive(Clone, Copy, Debug)]
pub struct Room {
    /// Time to decay by 60 dB.
    pub seconds: f32,
    pub damping_hz: f32,
    pub pre_delay_ms: f32,
}

/// Eight-line feedback delay network with diffusion, damping and slow modulation.
pub struct Reverb {
    at: usize,
    pre: [Line; 2],
    pre_delay: usize,
    diffuser: [[Line; 3]; 2],
    lines: [Line; LINES],
    damp: [OnePole; LINES],
    rumble: [OnePole; LINES],
    feedback: [f32; LINES],
    damping: f32,
    lfo: f32,
}
impl Reverb {
    pub fn new(room: Room) -> Self {
        let line = |n: usize| Line::new(n + 64);
        let mut r = Self {
            at: 0,
            pre: std::array::from_fn(|_| line(9600)),
            pre_delay: 1,
            diffuser: DIFFUSER_LEN.map(|side| side.map(line)),
            lines: LINE_LEN.map(|n| line(n as usize)),
            damp: Default::default(),
            rumble: Default::default(),
            feedback: [0.0; LINES],
            damping: 1.0,
            lfo: 0.0,
        };
        r.shape(room);
        r
    }

    /// Changes the room; safe while running.
    pub fn shape(&mut self, room: Room) {
        for (g, len) in self.feedback.iter_mut().zip(LINE_LEN) {
            *g = 10f32.powf(-3.0 * len / (room.seconds * RATE));
        }
        self.damping = OnePole::coef(room.damping_hz);
        self.pre_delay = ((room.pre_delay_ms * RATE / 1000.0) as usize).clamp(1, 9600);
    }

    /// Adds the wet signal of `input` to `out`.
    pub fn run(&mut self, input: &Block, out: &mut Block, wet: f32) {
        let phase = self.lfo;
        self.lfo = (self.lfo + BLOCK as f32 * 0.37 / RATE).fract();
        let drift = |p: f32, i: usize| (TAU * (p + i as f32 / LINES as f32)).sin() * 9.0;
        let from: [f32; LINES] = std::array::from_fn(|i| LINE_LEN[i] + drift(phase, i));
        let step: [f32; LINES] = std::array::from_fn(|i| (LINE_LEN[i] + drift(self.lfo, i) - from[i]) / BLOCK as f32);
        let rumble = OnePole::coef(120.0);
        for (n, (x, o)) in input.iter().zip(out).enumerate() {
            let feed = [self.diffuse(0, x[0]), self.diffuse(1, x[1])];
            let mut v = [0.0; LINES];
            for i in 0..LINES {
                let d = self.lines[i].read_frac(self.at, from[i] + step[i] * n as f32);
                let d = self.damp[i].low(d, self.damping);
                // Bass decays faster than the rest, which keeps the mix clear.
                v[i] = (d - 0.25 * self.rumble[i].low(d, rumble)) * self.feedback[i];
            }
            o[0] += (v[0] - v[2] + v[4] - v[6]) * wet;
            o[1] += (v[1] - v[3] + v[5] - v[7]) * wet;
            hadamard(&mut v);
            for i in 0..LINES {
                self.lines[i].write(self.at, v[i] + feed[i & 1] * 0.5 + DENORMAL_GUARD);
            }
            self.at = self.at.wrapping_add(1);
        }
    }

    #[inline]
    fn diffuse(&mut self, side: usize, x: f32) -> f32 {
        self.pre[side].write(self.at, x);
        let mut x = self.pre[side].read(self.at, self.pre_delay);
        for (line, len) in self.diffuser[side].iter_mut().zip(DIFFUSER_LEN[side]) {
            let d = line.read(self.at, len);
            let y = x + d * 0.62;
            line.write(self.at, y);
            x = d - y * 0.62;
        }
        x
    }
}

/// Orthonormal mix of the delay lines.
#[inline]
fn hadamard(v: &mut [f32; LINES]) {
    for half in [4, 2, 1] {
        for i in 0..LINES {
            if i & half == 0 {
                (v[i], v[i + half]) = (v[i] + v[i + half], v[i] - v[i + half]);
            }
        }
    }
    v.iter_mut().for_each(|x| *x *= 0.353_553_4);
}

/// Two slowly swept taps that widen pads.
pub struct Chorus {
    at: usize,
    line: [Line; 2],
    lfo: f32,
}
impl Chorus {
    pub fn new() -> Self {
        Self { at: 0, line: std::array::from_fn(|_| Line::new(2048)), lfo: 0.0 }
    }
    pub fn run(&mut self, input: &Block, out: &mut Block) {
        let sweep = |p: f32| [780.0 + 150.0 * (TAU * p).sin(), 900.0 + 170.0 * (TAU * (p * 2.0 + 0.3)).cos()];
        let from = sweep(self.lfo);
        self.lfo = (self.lfo + BLOCK as f32 * 0.23 / RATE).fract();
        let to = sweep(self.lfo);
        for (n, (x, o)) in input.iter().zip(out).enumerate() {
            let k = n as f32 / BLOCK as f32;
            for c in 0..2 {
                self.line[c].write(self.at, x[c]);
                // Each side hears the opposite tap for extra width.
                o[c] += x[c] * 0.8 + 0.5 * self.line[1 - c].read_frac(self.at, from[c] + (to[c] - from[c]) * k);
            }
            self.at = self.at.wrapping_add(1);
        }
    }
}

/// Look-ahead limiter: delays one block so the gain is already down when a peak arrives.
pub struct Limiter {
    held: Block,
    held_need: f32,
    gain: f32,
    release: f32,
}
pub const CEILING: f32 = 0.95;
impl Limiter {
    pub fn new() -> Self {
        Self { held: SILENCE, held_need: 1.0, gain: 1.0, release: block_rate(0.12) }
    }
    /// Replaces `io` with the limited previous block.
    pub fn run(&mut self, io: &mut Block) {
        let peak = io.iter().flatten().fold(0.0f32, |m, x| m.max(x.abs()));
        let need = if peak > CEILING { CEILING / peak } else { 1.0 };
        let released = self.gain + (1.0 - self.gain) * self.release;
        // Both ends of the ramp respect the held block, so every sample in between does too.
        let end = released.min(self.held_need).min(need);
        let step = (end - self.gain) / BLOCK as f32;
        let start = self.gain;
        std::mem::swap(io, &mut self.held);
        for (n, x) in io.iter_mut().enumerate() {
            let g = start + step * (n + 1) as f32;
            x[0] *= g;
            x[1] *= g;
        }
        self.gain = end;
        self.held_need = need;
    }
}

/// In-place inverse FFT (radix 2, unnormalised).
pub fn inverse_fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    debug_assert!(n.is_power_of_two() && im.len() == n);
    let bits = n.trailing_zeros();
    for i in 0..n {
        let j = i.reverse_bits() >> (usize::BITS - bits);
        if j > i {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let twiddle: Vec<(f32, f32)> =
        (0..n / 2).map(|k| (std::f64::consts::TAU * k as f64 / n as f64).sin_cos()).map(|(s, c)| (c as f32, s as f32)).collect();
    let mut half = 1;
    while half < n {
        let stride = n / (2 * half);
        for start in (0..n).step_by(2 * half) {
            for k in 0..half {
                let (wr, wi) = twiddle[k * stride];
                let (a, b) = (start + k, start + k + half);
                let (tr, ti) = (re[b] * wr - im[b] * wi, re[b] * wi + im[b] * wr);
                (re[b], im[b]) = (re[a] - tr, im[a] - ti);
                (re[a], im[a]) = (re[a] + tr, im[a] + ti);
            }
        }
        half *= 2;
    }
}
