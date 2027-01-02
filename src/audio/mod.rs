//! Music, effects and ambience, mixed into one SDL3 stream.
//!
//! `Bank` decodes the recorded effects on a background thread at start-up. `Engine` mixes them with Kaia's lines from `crate::voice` and
//! the adaptive score of `crate::music` inside the audio callback. The game talks to it through atomics (state) and a bounded queue
//! (one-shots), so neither side waits.
mod ambience;
mod bank;
mod dsp;
mod engine;
mod pad;
#[cfg(test)]
mod lab;
mod recorded;
mod sample;
mod sfx;
mod shots;
#[cfg(test)]
mod tests;

use crate::{
    music::{self, Mood, Score, Sting},
    types::*,
    voice::Line,
};
pub use ambience::Surroundings;
use bank::Bank;
use engine::{Command, Controls, Engine};
use pad::{Order, Pad, Shake};
use sdl3::audio::{AudioCallback, AudioFormat, AudioSpec, AudioStream, AudioStreamWithCallback};
use std::sync::{
    Arc,
    mpsc::{SyncSender, sync_channel},
};

pub const SAMPLE_RATE: u32 = dsp::RATE as u32;
const QUEUE: usize = 256;
/// Frames between two searches for the sound of a gamepad.
const SEARCH: u32 = 150;

#[derive(Default)]
pub struct Audio {
    /// `None` without an audio device: every call is then a no-op.
    out: Option<Output>,
    /// The speaker and the motors of a DualSense on a cable.
    pad: Option<Pad>,
    /// Steps until it is looked for again: its sound turns up a moment after its buttons.
    search: u32,
    /// The player is holding it.
    held: bool,
    sfx: f32,
}

struct Output {
    stream: AudioStreamWithCallback<Speaker>,
    controls: Arc<Controls>,
    commands: SyncSender<Command>,
    score: Score,
    suspended: bool,
    bank: Arc<Bank>,
    system: sdl3::AudioSubsystem,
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
        Self { out, ..Default::default() }
    }

    /// Starts an effect at a world position.
    pub fn play(&mut self, s: Sfx, at: Vec3) {
        self.send(Command::Play(s, at), at);
        if let Some(p) = self.pad.as_mut().filter(|_| self.held) {
            p.hear(s, self.sfx)
        }
    }

    /// A knock of something loose: `gain` and `rate` say how hard and how big.
    pub fn knock(&mut self, s: Sfx, at: Vec3, gain: f32, rate: f32) {
        self.send(Command::Knock(s, at, gain, rate), at);
    }

    /// Every frame: `wired` while a DualSense on a cable may be used, `held` while the player plays with it.
    pub fn gamepad(&mut self, wired: bool, held: bool) {
        self.held = held;
        if !wired {
            (self.pad, self.search) = (None, 0);
        } else if self.pad.is_none() && let Some(o) = &self.out {
            if self.search == 0 {
                self.pad = Pad::open(&o.system, o.bank.clone());
                self.search = SEARCH;
            }
            self.search -= 1;
        }
    }
    /// Shakes the gamepad by sound; false where its motors have to do it.
    pub fn rumble(&mut self, strength: f32, seconds: f32) -> bool {
        let Some(p) = self.pad.as_ref().filter(|_| self.held) else { return false };
        p.order(Order::Shake(Shake::rumble(strength, seconds)));
        true
    }
    /// Sound leaves through the speaker of the gamepad.
    pub fn on_gamepad(&self) -> bool {
        self.pad.as_ref().is_some_and(|p| p.speaker)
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

    /// Tells the music what is going on and what just happened.
    pub fn score(&mut self, mood: Mood, stings: &[Sting]) {
        if let Some(o) = &self.out {
            o.score.set_mood(mood);
            stings.iter().for_each(|&s| o.score.sting(s));
        }
    }

    /// Slider positions, 0..1.
    pub fn volumes(&mut self, music: f32, sfx: f32) {
        self.sfx = sfx;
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
        let (score, player) = music::open();
        let bank = Bank::in_background();
        let speaker = Speaker { engine: Engine::new(bank.clone(), player, controls.clone(), inbox) };
        let stream = audio.open_playback_stream(&spec, speaker).map_err(|e| e.to_string())?;
        stream.resume().map_err(|e| e.to_string())?;
        Ok(Self { stream, controls, commands, score, suspended: false, bank, system: audio })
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

/// Offline rendering for the tests and the analysis tools: no device, fully reproducible.
#[cfg(test)]
#[derive(Clone, Debug, Default)]
struct Take {
    seconds: f32,
    mood: Mood,
    /// Effects by time in seconds; the listener stands at the origin with its right along +X.
    sounds: Vec<(f32, Sfx, Vec3)>,
    /// Later moods by time.
    moods: Vec<(f32, Mood)>,
    music_volume: f32,
    sfx_volume: f32,
    around: Surroundings,
}

/// Renders `take` as interleaved stereo at `SAMPLE_RATE`.
#[cfg(test)]
fn render(bank: Arc<Bank>, take: &Take) -> Vec<f32> {
    let controls = Arc::new(Controls::default());
    controls.set_volumes(take.music_volume, take.sfx_volume);
    controls.set_surroundings(&take.around);
    let (score, player) = music::open();
    score.set_mood(take.mood);
    while take.music_volume > 0.0 && !score.ready() {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let (commands, inbox) = sync_channel(QUEUE);
    let mut engine = Engine::new(bank, player, controls, inbox);
    let mut out = vec![0.0; (take.seconds * dsp::RATE) as usize * 2];
    let (mut sounds, mut moods) = (take.sounds.iter().peekable(), take.moods.iter().peekable());
    for (i, chunk) in out.chunks_mut(2 * dsp::BLOCK).enumerate() {
        let now = (i * dsp::BLOCK) as f32 / dsp::RATE;
        while let Some(&(_, s, at)) = sounds.next_if(|s| s.0 <= now) {
            let _ = commands.try_send(Command::Play(s, at));
        }
        while let Some(&(_, m)) = moods.next_if(|c| c.0 <= now) {
            score.set_mood(m);
        }
        engine.fill(chunk);
    }
    out
}
