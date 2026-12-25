//! 16-bit sample storage, loudness normalisation and interpolated playback.
use super::dsp::*;

/// Loudness every sample is normalised to; the relative levels live in the gain tables.
const NOMINAL_LEVEL: f32 = 0.125;
/// Frames read around the play position by the interpolator.
const GUARD: usize = 4;

pub struct Sample {
    pcm: Box<[i16]>,
    stereo: bool,
    looped: bool,
    frames: usize,
    /// Pitch at which it was synthesised.
    pub hz: f32,
    scale: f32,
}

impl Sample {
    pub fn one_shot(x: &[f32], hz: f32) -> Self {
        Self::pack(&[x], hz, false)
    }
    pub fn looped(channels: &[&[f32]], hz: f32) -> Self {
        Self::pack(channels, hz, true)
    }

    fn pack(channels: &[&[f32]], hz: f32, looped: bool) -> Self {
        let frames = channels.iter().map(|c| c.len()).min().unwrap_or(0);
        let peak = channels.iter().flat_map(|c| c.iter()).fold(1e-9f32, |m, x| m.max(x.abs()));
        let to_pcm = 32_767.0 / peak;
        let mut pcm = Vec::with_capacity((frames + GUARD) * channels.len());
        for i in 0..frames + GUARD {
            for c in channels {
                let x = if i < frames { c[i] } else if looped && frames > 0 { c[i % frames] } else { 0.0 };
                pcm.push((x * to_pcm) as i16);
            }
        }
        let level = NOMINAL_LEVEL / channels.iter().map(|c| loudness(c)).fold(1e-9, f32::max);
        Self { pcm: pcm.into(), stereo: channels.len() == 2, looped, frames, hz, scale: level * peak / 32_767.0 }
    }

    pub fn seconds(&self) -> f32 {
        self.frames as f32 / RATE
    }
    pub fn frames(&self) -> usize {
        self.frames
    }
    pub fn bytes(&self) -> usize {
        self.pcm.len() * 2
    }

    /// Reads one block at `step` frames per output frame. Returns false when a one-shot has ended.
    pub fn read(&self, pos: &mut f64, step: f64, out: &mut Block) -> bool {
        let width = 1 + self.stereo as usize;
        for o in out.iter_mut() {
            let mut i = *pos as usize;
            if i >= self.frames {
                if !self.looped || self.frames == 0 {
                    *o = [0.0; 2];
                    continue;
                }
                *pos %= self.frames as f64;
                i = *pos as usize;
            }
            let f = (*pos - i as f64) as f32;
            let w = &self.pcm[i * width..(i + GUARD) * width];
            *o = if self.stereo {
                [hermite([w[0], w[2], w[4], w[6]], f) * self.scale, hermite([w[1], w[3], w[5], w[7]], f) * self.scale]
            } else {
                [hermite([w[0], w[1], w[2], w[3]], f) * self.scale; 2]
            };
            *pos += step;
        }
        self.looped || *pos < self.frames as f64
    }
}

/// Four-point, third-order interpolation between `y[1]` and `y[2]`.
#[inline]
fn hermite(y: [i16; 4], f: f32) -> f32 {
    let [a, b, c, d] = y.map(|v| v as f32);
    let c1 = 0.5 * (c - a);
    let c2 = a - 2.5 * b + 2.0 * c - 0.5 * d;
    let c3 = 0.5 * (d - a) + 1.5 * (b - c);
    ((c3 * f + c2) * f + c1) * f + b
}

/// Highest 50 ms level after a rough ear-like weighting (less bass, slightly more treble).
pub fn loudness(x: &[f32]) -> f32 {
    let (mut bass, mut treble) = (Svf::new(75.0, 0.7), Svf::new(1600.0, 0.7));
    let weighted: Vec<f32> = x
        .iter()
        .map(|&x| {
            let x = bass.run(x).2;
            x + 0.6 * treble.run(x).2
        })
        .collect();
    weighted.chunks(2400).map(|c| (c.iter().map(|x| x * x).sum::<f32>() / 2400.0).sqrt()).fold(0.0, f32::max)
}
