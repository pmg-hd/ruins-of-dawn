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
                let x = if i < frames {
                    c[i]
                } else if looped && frames > 0 {
                    c[i % frames]
                } else {
                    0.0
                };
                pcm.push((x * to_pcm) as i16);
            }
        }
        let level = NOMINAL_LEVEL / channels.iter().map(|c| loudness(c)).fold(1e-9, f32::max);
        Self { pcm: pcm.into(), stereo: channels.len() == 2, looped, frames, hz, scale: level * peak / 32_767.0 }
    }

    #[cfg(test)]
    pub fn is_looped(&self) -> bool {
        self.looped
    }
    #[cfg(test)]
    pub fn seconds(&self) -> f32 {
        self.frames as f32 / RATE
    }
    pub fn frames(&self) -> usize {
        self.frames
    }
    #[cfg(test)]
    pub fn bytes(&self) -> usize {
        self.pcm.len() * 2
    }

    /// Reads one block at `step` frames per output frame. Returns false when a one-shot has ended.
    pub fn read(&self, pos: &mut Playhead, step: f32, out: &mut Block) -> bool {
        let k = self.scale;
        if self.stereo {
            scan(self.frames, self.looped, pos, step, out, |i, f| {
                let w = &self.pcm[2 * i..2 * i + 2 * GUARD];
                let side = |c: usize| hermite([w[c], w[c + 2], w[c + 4], w[c + 6]].map(f32::from), f) * k;
                [side(0), side(1)]
            })
        } else {
            scan(self.frames, self.looped, pos, step, out, |i, f| {
                let w = &self.pcm[i..i + GUARD];
                [hermite([w[0], w[1], w[2], w[3]].map(f32::from), f) * k; 2]
            })
        }
    }
}

/// Reads one block of a mono recording. Returns false when it has ended.
pub fn read_recording(pcm: &[f32], pos: &mut Playhead, step: f32, out: &mut Block) -> bool {
    scan(pcm.len().saturating_sub(GUARD), false, pos, step, out, |i, f| {
        let w = &pcm[i..i + GUARD];
        [hermite([w[0], w[1], w[2], w[3]], f); 2]
    })
}

/// Walks a block of fractional positions; `at(frame, fraction)` reads the source.
#[inline(always)]
fn scan(frames: usize, looped: bool, pos: &mut Playhead, step: f32, out: &mut Block, at: impl Fn(usize, f32) -> Frame2) -> bool {
    let step = (step as f64 * ONE) as u64;
    let end = (frames as u64) << 32;
    for o in out.iter_mut() {
        if pos.0 >= end {
            if !looped || end == 0 {
                *o = [0.0; 2];
                continue;
            }
            pos.0 %= end;
        }
        let fraction = (pos.0 as u32 >> 8) as f32 * (1.0 / (1u32 << 24) as f32);
        *o = at((pos.0 >> 32) as usize, fraction);
        pos.0 += step;
    }
    looped || pos.0 < end
}

/// Position inside a sample in 32.32 fixed point.
#[derive(Clone, Copy, Debug, Default)]
pub struct Playhead(u64);
const ONE: f64 = (1u64 << 32) as f64;
impl Playhead {
    pub const START: Self = Self(0);
    pub fn at(frame: usize) -> Self {
        Self((frame as u64) << 32)
    }
}

/// Four-point, third-order interpolation between `y[1]` and `y[2]`.
#[inline(always)]
fn hermite([a, b, c, d]: [f32; 4], f: f32) -> f32 {
    let c1 = 0.5 * (c - a);
    let c2 = a - 2.5 * b + 2.0 * c - 0.5 * d;
    let c3 = 0.5 * (d - a) + 1.5 * (b - c);
    ((c3 * f + c2) * f + c1) * f + b
}

/// Rough ear-like weighting: less bass, slightly more treble.
fn weighted(x: &[f32]) -> Vec<f32> {
    let (mut bass, mut treble) = (Svf::new(75.0, 0.7), Svf::new(1600.0, 0.7));
    let mut weigh = |x: f32| {
        let x = bass.run(x).2;
        x + 0.6 * treble.run(x).2
    };
    x.iter().map(|&x| weigh(x)).collect()
}

/// Highest 50 ms level.
pub fn loudness(x: &[f32]) -> f32 {
    weighted(x).chunks(2400).map(|c| (c.iter().map(|x| x * x).sum::<f32>() / 2400.0).sqrt()).fold(0.0, f32::max)
}

#[cfg(test)]
pub fn weighted_rms(x: &[f32]) -> f32 {
    (weighted(x).iter().map(|x| x * x).sum::<f32>() / x.len().max(1) as f32).sqrt()
}
