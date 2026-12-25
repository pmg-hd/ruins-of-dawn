//! Offline synthesis primitives. They all add to a buffer, so sounds are built up in layers.
use super::dsp::*;
use std::f32::consts::TAU;

/// Adds a decaying sinusoid: `amp` falls by 60 dB in `t60` seconds.
pub fn ring(out: &mut [f32], hz: f32, amp: f32, t60: f32, phase: f32) {
    if hz >= RATE * 0.45 {
        return;
    }
    let decay = 10f32.powf(-3.0 / (t60 * RATE));
    let (s, c) = (TAU * hz / RATE).sin_cos();
    let (s, c) = (s * decay, c * decay);
    let (mut y, mut x) = phase.sin_cos();
    (x, y) = (x * amp, y * amp);
    // Past 80 dB of decay nothing is audible.
    let n = out.len().min((t60 * 1.33 * RATE) as usize);
    for o in &mut out[..n] {
        *o += y;
        (x, y) = (x * c - y * s, x * s + y * c);
    }
}

/// White noise through a band-pass, scaled so that its level does not depend on the width of the band.
pub struct NoiseBand {
    rng: Rng,
    filter: Svf,
    q: f32,
    gain: f32,
}
impl NoiseBand {
    pub fn new(hz: f32, q: f32, seed: u32) -> Self {
        let mut n = Self { rng: Rng::new(seed), filter: Svf::default(), q, gain: 0.0 };
        n.tune(hz);
        n
    }
    pub fn tune(&mut self, hz: f32) {
        self.filter.tune(hz, self.q);
        let width = (std::f32::consts::FRAC_PI_2 * hz / self.q).min(RATE * 0.5);
        self.gain = 0.5 * (3.0 * RATE * 0.5 / width).sqrt();
    }
    #[inline]
    pub fn next(&mut self) -> f32 {
        self.filter.run(self.rng.signed()).1 * self.gain
    }
}

/// Adds a short noise burst around `hz`: the sound of the hammer, finger or stick.
pub fn knock(out: &mut [f32], hz: f32, q: f32, amp: f32, t60: f32, seed: u32) {
    let mut noise = NoiseBand::new(hz, q, seed);
    let decay = 10f32.powf(-3.0 / (t60 * RATE));
    let mut e = amp;
    let n = out.len().min((t60 * 1.33 * RATE) as usize);
    for o in &mut out[..n] {
        *o += noise.next() * e;
        e *= decay;
    }
}

pub fn silence(secs: f32) -> Vec<f32> {
    vec![0.0; (secs * RATE) as usize]
}

/// Fades both ends so that a sample never starts or stops with a click.
pub fn soften_ends(x: &mut [f32], fade_in: f32, fade_out: f32) {
    let (a, b) = ((fade_in * RATE) as usize, (fade_out * RATE) as usize);
    let n = x.len();
    for (i, v) in x[..a.min(n)].iter_mut().enumerate() {
        *v *= i as f32 / a as f32;
    }
    for (i, v) in x[n - b.min(n)..].iter_mut().rev().enumerate() {
        *v *= i as f32 / b as f32;
    }
}

/// Membrane whose pitch drops right after the hit.
pub fn membrane(out: &mut [f32], hz: f32, bend: f32, amp: f32, t60: f32) {
    let decay = 10f32.powf(-3.0 / (t60 * RATE));
    let (mut phase, mut e) = (0.0f32, amp);
    for (i, o) in out.iter_mut().enumerate() {
        let t = i as f32 / RATE;
        phase = (phase + hz * (1.0 + bend * (-t / 0.028).exp()) / RATE).fract();
        *o += (phase * TAU).sin() * e;
        e *= decay;
    }
}

/// Soft clipping that keeps full scale at full scale.
pub fn saturate(x: &mut [f32], drive: f32) {
    let k = drive / drive.tanh();
    x.iter_mut().for_each(|v| *v = (*v * drive).tanh() / drive * k);
}
