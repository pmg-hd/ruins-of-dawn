//! Processors of the final mix. They work on whole blocks and never allocate after they are built.
use super::bank::TICKS;

/// Ticks per block.
pub const SPAN: usize = 64;
/// Output frames per block.
pub const FRAMES: usize = SPAN * 2;

/// Doubles the sample rate.
pub struct Doubler {
    past: [f32; 2 * Self::REACH + SPAN],
}
impl Doubler {
    const REACH: usize = 12;
    pub fn new() -> Self {
        // Computed here, not in the audio callback.
        Self::weights();
        Self { past: [0.0; 2 * Self::REACH + SPAN] }
    }
    /// Half-band weights for the samples in between, from the nearest pair outwards.
    fn weights() -> &'static [f32; Self::REACH] {
        static WEIGHTS: std::sync::LazyLock<[f32; Doubler::REACH]> = std::sync::LazyLock::new(|| {
            let raw: [f64; Doubler::REACH] = std::array::from_fn(|i| {
                let t = i as f64 + 0.5;
                let window = (t / (Doubler::REACH as f64 + 0.5) * std::f64::consts::FRAC_PI_2).cos().powf(1.6);
                (std::f64::consts::PI * t).sin() / (std::f64::consts::PI * t) * window
            });
            let sum: f64 = raw.iter().sum::<f64>() * 2.0;
            raw.map(|w| (w / sum) as f32)
        });
        &WEIGHTS
    }
    /// Adds `x` at twice the rate to `out`.
    pub fn add(&mut self, x: &[f32], out: &mut [f32]) {
        const R: usize = Doubler::REACH;
        let n = x.len();
        self.past.copy_within(n..n + 2 * R, 0);
        self.past[2 * R..2 * R + n].copy_from_slice(x);
        let weights = Self::weights();
        for (i, pair) in out.chunks_exact_mut(2).take(n).enumerate() {
            let near = &self.past[i + 1..i + 1 + 2 * R];
            pair[0] += near[R - 1];
            pair[1] += (0..R).map(|k| weights[k] * (near[R - 1 - k] + near[R + k])).sum::<f32>();
        }
    }
}

struct Delay<const N: usize> {
    line: Box<[f32; N]>,
    at: usize,
}
impl<const N: usize> Delay<N> {
    fn new() -> Self {
        Self { line: Box::new([0.0; N]), at: 0 }
    }
    /// Passes every frequency at the same level and smears it in time.
    fn diffuse(&mut self, x: f32, g: f32) -> f32 {
        let old = self.line[self.at];
        let new = x + g * old;
        self.line[self.at] = new;
        self.at = (self.at + 1) % N;
        old - g * new
    }
}

/// Turns a mono send into the difference between the two sides: wide on speakers and headphones, and gone in mono.
pub struct Wide(Delay<149>, Delay<331>, Delay<557>);
impl Wide {
    pub fn new() -> Self {
        Self(Delay::new(), Delay::new(), Delay::new())
    }
    pub fn add(&mut self, x: &[f32; SPAN], left: &mut [f32; SPAN], right: &mut [f32; SPAN]) {
        for ((&x, l), r) in x.iter().zip(left).zip(right) {
            let a = self.0.diffuse(x, 0.55);
            let b = self.1.diffuse(a, 0.55);
            let side = self.2.diffuse(b, 0.5);
            *l += side;
            *r -= side;
        }
    }
}

/// Concert hall: eight delay lines that feed each other.
pub struct Hall {
    early: [Delay<211>; 1],
    smear: Delay<379>,
    lines: Box<[[f32; 8]; Self::SIZE]>,
    at: usize,
    damp: [f32; 8],
    keep: [f32; 8],
    secs: f32,
    body: f32,
}
impl Hall {
    const SIZE: usize = 4096;
    const LENGTHS: [usize; 8] = [743, 877, 1013, 1163, 1301, 1481, 1667, 1873];
    const PREDELAY: usize = TICKS as usize * 18 / 1000;
    pub fn new() -> Self {
        Self {
            early: [Delay::new()],
            smear: Delay::new(),
            lines: Box::new([[0.0; 8]; Self::SIZE]),
            at: 0,
            damp: [0.0; 8],
            keep: [0.0; 8],
            secs: 0.0,
            body: 0.0,
        }
    }
    /// Time to fall by 60 dB.
    pub fn set_secs(&mut self, secs: f32) {
        if (secs - self.secs).abs() > 0.01 {
            self.secs = secs;
            self.keep = Self::LENGTHS.map(|n| 0.001f32.powf(n as f32 / TICKS as f32 / secs) / 8f32.sqrt());
        }
    }
    pub fn add(&mut self, x: &[f32; SPAN], left: &mut [f32; SPAN], right: &mut [f32; SPAN]) {
        const MASK: usize = Hall::SIZE - 1;
        for ((&x, l), r) in x.iter().zip(left).zip(right) {
            // Basses stay dry, or they turn to mud.
            self.body += 0.045 * (x - self.body);
            let input = self.early[0].diffuse(x - self.body, 0.6);
            let input = self.smear.diffuse(input, 0.6) * 0.35;
            let mut v: [f32; 8] = std::array::from_fn(|i| self.lines[(self.at + Self::SIZE - Self::LENGTHS[i] - Self::PREDELAY) & MASK][i]);
            *l += v[0] - v[2] + v[4] - v[6];
            *r += v[1] - v[3] + v[5] - v[7];
            for i in 0..8 {
                self.damp[i] += 0.62 * (self.lines[(self.at + Self::SIZE - Self::LENGTHS[i]) & MASK][i] - self.damp[i]);
                v[i] = self.damp[i] * self.keep[i];
            }
            // Hadamard matrix: every line feeds every other with the same energy.
            for half in [4, 2, 1] {
                for i in 0..8 {
                    if i & half == 0 {
                        (v[i], v[i | half]) = (v[i] + v[i | half], v[i] - v[i | half]);
                    }
                }
            }
            self.lines[self.at] = v.map(|v| v + input);
            self.at = (self.at + 1) & MASK;
        }
    }
}

/// Smooth low-pass that a menu closes over the music.
#[derive(Default)]
pub struct Veil {
    state: [[f32; 2]; 2],
}
impl Veil {
    /// `amount` 0 leaves the sound alone, 1 lets only the warmth through.
    pub fn apply(&mut self, out: &mut [f32; 2 * FRAMES], amount: f32) {
        if amount < 0.001 {
            self.state = [[0.0; 2]; 2];
            return;
        }
        let cutoff = 18_000.0 * (430.0f32 / 18_000.0).powf(amount);
        let g = (std::f32::consts::PI * cutoff / 48_000.0).tan();
        let (k, wet) = (1.3, (amount * 20.0).min(1.0));
        let d = 1.0 / (1.0 + g * (g + k));
        for frame in out.chunks_exact_mut(2) {
            for (x, [a, b]) in frame.iter_mut().zip(&mut self.state) {
                let v3 = *x - *b;
                let v1 = d * (*a + g * v3);
                let v2 = *b + g * v1;
                (*a, *b) = (2.0 * v1 - *a, 2.0 * v2 - *b);
                *x += (v2 * (1.0 - 0.35 * amount) - *x) * wet;
            }
        }
    }
}

/// Keeps peaks under the ceiling. Looks one block ahead, so the gain is already down when the peak arrives.
pub struct Limiter {
    held: [f32; 2 * FRAMES],
    gain: f32,
}
impl Limiter {
    const CEILING: f32 = 0.80;
    pub fn new() -> Self {
        Self { held: [0.0; 2 * FRAMES], gain: 1.0 }
    }
    /// Gives back the previous block, limited, and keeps this one.
    pub fn swap(&mut self, x: &mut [f32; 2 * FRAMES]) {
        let need = |x: &[f32]| Self::CEILING / x.iter().fold(Self::CEILING, |m, v| m.max(v.abs()));
        let slow = self.gain + (1.0 - self.gain) * 0.012;
        let to = slow.min(need(x)).min(need(&self.held));
        for i in 0..FRAMES {
            let g = self.gain + (to - self.gain) * (i + 1) as f32 / FRAMES as f32;
            for c in 0..2 {
                (x[2 * i + c], self.held[2 * i + c]) = (self.held[2 * i + c] * g, x[2 * i + c]);
            }
        }
        self.gain = to;
    }
}
