//! Music, effects and ambience, mixed into one SDL3 stream.
//!
//! `Bank` decodes the recorded effects and synthesises the instruments on background threads at start-up. `Engine` mixes them, plus Kaia's recorded lines from `crate::voice`, inside the audio callback. The game talks to it through atomics (state)
//! and a bounded queue (one-shots), so neither side waits.
mod ambience;
mod bank;
mod dsp;
mod engine;
mod instruments;
#[cfg(test)]
mod lab;
mod music;
mod recorded;
mod sample;
mod score;
mod sfx;
mod shots;
mod synth;
#[cfg(test)]
mod tests;
mod themes;

use crate::{music::{Mood, Sting}, types::*, voice::Line};
pub use ambience::Surroundings;
use bank::Bank;
use engine::{Command, Controls, Engine};
use sdl3::audio::{AudioCallback, AudioFormat, AudioSpec, AudioStream, AudioStreamWithCallback};
use std::sync::{
    Arc,
    mpsc::{SyncSender, sync_channel},
};

pub const SAMPLE_RATE: u32 = dsp::RATE as u32;
const QUEUE: usize = 256;

#[derive(Default)]
pub struct Audio {
    /// `None` without an audio device: every call is then a no-op.
    out: Option<Output>,
}

struct Output {
    stream: AudioStreamWithCallback<Speaker>,
    controls: Arc<Controls>,
    commands: SyncSender<Command>,
    suspended: bool,
}

impl Audio {
    /// Returns a silent instance when there is no audio device; never fails.
    pub fn new(sdl: Option<&sdl3::Sdl>) -> Self {
        let out = sdl.and_then(|sdl| match Output::open(sdl) {
            Ok(o) => Some(o),
            Err(e) => {
                log::warn!("no audio: {e}");
                None
            }
        });
        Self { out }
    }

    /// Starts an effect at a world position.
    pub fn play(&mut self, s: Sfx, at: Vec3) {
        self.send(Command::Play(s, at), at);
    }

    /// Kaia speaks; a new line cuts off the previous one.
    pub fn say(&mut self, line: Line, at: Vec3) {
        self.send(Command::Say(line, at), at);
    }

    fn send(&mut self, c: Command, at: Vec3) {
        if let Some(o) = self.out.as_ref().filter(|o| !o.suspended && at.is_finite()) {
            // A full queue means hundreds of pending sounds: losing one is inaudible.
            let _ = o.commands.try_send(c);
        }
    }

    pub fn set_listener(&mut self, pos: Vec3, right: Vec3) {
        if let Some(o) = &self.out {
            o.controls.set_listener(pos, right);
        }
    }

    pub fn surroundings(&mut self, s: Surroundings) {
        if let Some(o) = &self.out {
            o.controls.set_surroundings(&s);
        }
    }

    /// Tells the music what is going on.
    pub fn score(&mut self, mood: Mood, _stings: &[Sting]) {
        if let Some(o) = &self.out {
            o.controls.set_music(mood.scene);
        }
    }

    /// Slider positions, 0..1.
    pub fn volumes(&mut self, music: f32, sfx: f32) {
        if let Some(o) = &self.out {
            o.controls.set_volumes(music, sfx);
        }
    }

    /// Stops the device while the app is in the background.
    pub fn suspend(&mut self, on: bool) {
        let Some(o) = self.out.as_mut().filter(|o| o.suspended != on) else { return };
        o.suspended = on;
        let done = if on {
            o.stream.pause()
        } else {
            let _ = o.commands.try_send(Command::FadeIn);
            o.stream.resume()
        };
        if let Err(e) = done {
            log::warn!("audio suspend({on}): {e}");
        }
    }

    pub fn update(&mut self, _dt: f32) {}
}

impl Output {
    fn open(sdl: &sdl3::Sdl) -> Result<Self, String> {
        let audio = sdl.audio().map_err(|e| e.to_string())?;
        let spec = AudioSpec { freq: Some(SAMPLE_RATE as i32), channels: Some(2), format: Some(AudioFormat::f32_sys()) };
        let controls = Arc::new(Controls::default());
        let (commands, inbox) = sync_channel(QUEUE);
        let speaker = Speaker { engine: Engine::new(Bank::in_background(), controls.clone(), inbox) };
        let stream = audio.open_playback_stream(&spec, speaker).map_err(|e| e.to_string())?;
        stream.resume().map_err(|e| e.to_string())?;
        Ok(Self { stream, controls, commands, suspended: false })
    }
}

impl Drop for Output {
    fn drop(&mut self) {
        // The sdl3 crate frees the callback before it destroys the stream, so detach the callback first. This waits for a
        // running callback to finish.
        unsafe { sdl3::sys::audio::SDL_SetAudioStreamGetCallback(self.stream.raw(), None, std::ptr::null_mut()) };
    }
}

/// The callback side: owns the engine.
struct Speaker {
    engine: Engine,
}

impl AudioCallback<f32> for Speaker {
    fn callback(&mut self, stream: &mut AudioStream, requested: i32) {
        let mut chunk = [0.0f32; 1024];
        let mut left = requested.max(0) as usize;
        while left > 0 {
            let n = left.min(chunk.len());
            self.engine.fill(&mut chunk[..n]);
            if stream.put_data_f32(&chunk[..n]).is_err() {
                return;
            }
            left -= n;
        }
    }
}

/// Offline rendering, used by the tests and the analysis tools: no device, fully reproducible.
#[derive(Clone, Debug, Default)]
pub struct Take {
    pub seconds: f32,
    pub music: Music,
    /// Where the first track starts.
    pub from_beat: f32,
    /// Effects by time in seconds; the listener stands at the origin with its right along +X.
    pub sounds: Vec<(f32, Sfx, Vec3)>,
    /// Later track changes by time.
    pub changes: Vec<(f32, Music)>,
    pub music_volume: f32,
    pub sfx_volume: f32,
    pub around: Surroundings,
}

/// Renders `take` as interleaved stereo at `SAMPLE_RATE`.
pub fn render(take: &Take) -> Vec<f32> {
    render_with(Bank::complete(), take)
}

fn render_with(bank: Arc<Bank>, take: &Take) -> Vec<f32> {
    let controls = Arc::new(Controls::default());
    controls.set_volumes(take.music_volume, take.sfx_volume);
    controls.set_music(take.music);
    controls.set_surroundings(&take.around);
    let (commands, inbox) = sync_channel(QUEUE);
    let mut engine = Engine::new(bank, controls.clone(), inbox);
    engine.seek(take.music, take.from_beat);
    let mut out = vec![0.0; (take.seconds * dsp::RATE) as usize * 2];
    let (mut sounds, mut changes) = (take.sounds.iter().peekable(), take.changes.iter().peekable());
    for (i, chunk) in out.chunks_mut(2 * dsp::BLOCK).enumerate() {
        let now = (i * dsp::BLOCK) as f32 / dsp::RATE;
        while let Some(&(_, s, at)) = sounds.next_if(|s| s.0 <= now) {
            let _ = commands.try_send(Command::Play(s, at));
        }
        while let Some(&(_, m)) = changes.next_if(|c| c.0 <= now) {
            controls.set_music(m);
        }
        engine.fill(chunk);
    }
    out
}
