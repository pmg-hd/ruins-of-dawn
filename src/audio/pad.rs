//! The sound of a DualSense on a cable. There it is an audio device of four channels: two for its speaker and two that drive the motors
//! of the grips, so that vibration is a sound too. Over Bluetooth there is none, and it shakes like any other gamepad.
use super::{
    bank::Bank,
    dsp,
    sample::{Playhead, Sample},
    sfx::Cue,
};
use crate::types::Sfx;
use sdl3::{
    AudioSubsystem,
    audio::{AudioCallback, AudioDevice, AudioFormat, AudioSpec, AudioStream, AudioStreamWithCallback},
};
use std::sync::{
    Arc,
    mpsc::{Receiver, SyncSender, sync_channel},
};

const CHANNELS: usize = 4;

pub(super) enum Order {
    /// Through the speaker, at that level.
    Play(Sfx, f32),
    Shake(Shake),
}

/// One pulse of the motors.
#[derive(Clone, Copy, Debug)]
pub(super) struct Shake {
    /// Left and right, 0..1.
    force: [f32; 2],
    seconds: f32,
    /// Hz at its start and end.
    pitch: (f32, f32),
}
impl Shake {
    pub fn rumble(strength: f32, seconds: f32) -> Self {
        Self { force: [strength.clamp(0.0, 1.0); 2], seconds: seconds.clamp(0.03, 3.0) * 1.3, pitch: (78.0, 46.0) }
    }
    /// Small things that motors with a weight could not tell. `left` alternates with every step.
    fn of(s: Sfx, left: bool) -> Option<Self> {
        let both = |force, seconds, pitch| Some(Self { force: [force; 2], seconds, pitch });
        let (near, far) = if left { (1.0, 0.25) } else { (0.25, 1.0) };
        match s {
            Sfx::StepStone => Some(Self { force: [0.11 * near, 0.11 * far], seconds: 0.035, pitch: (130.0, 90.0) }),
            Sfx::StepGrass => Some(Self { force: [0.06 * near, 0.06 * far], seconds: 0.05, pitch: (90.0, 70.0) }),
            Sfx::Shot => Some(Self { force: [0.55 * near, 0.55 * far], seconds: 0.06, pitch: (190.0, 80.0) }),
            Sfx::Land => both(0.2, 0.07, (90.0, 55.0)),
            Sfx::LedgeGrab => both(0.22, 0.05, (120.0, 80.0)),
            Sfx::Climb => both(0.08, 0.08, (90.0, 70.0)),
            Sfx::Gem => both(0.10, 0.05, (230.0, 260.0)),
            Sfx::Heal => both(0.16, 0.45, (60.0, 95.0)),
            _ => None,
        }
    }
}
/// What she holds or picks up sounds from the hands of the player.
fn in_hand(s: Sfx) -> bool {
    matches!(s, Sfx::Gem | Sfx::Heal | Sfx::Relic | Sfx::Checkpoint | Sfx::LedgeGrab | Sfx::Tick)
}

pub(super) struct Pad {
    stream: AudioStreamWithCallback<Hands>,
    orders: SyncSender<Order>,
    left: bool,
    /// The speaker is free. It is not when the system already plays everything through the gamepad.
    pub speaker: bool,
}

/// Its name as an audio device: "Speakers (DualSense Wireless Controller)", on older systems without the first word.
fn belongs(name: &str) -> bool {
    let name = name.to_lowercase();
    name.contains("dualsense") || name.contains("wireless controller")
}

impl Pad {
    pub fn open(audio: &AudioSubsystem, bank: Arc<Bank>) -> Option<Self> {
        // `AudioDevice` closes what it stands for, which does nothing to a device that is not open.
        let device = audio.audio_playback_device_ids().ok()?.into_iter().map(|id| AudioDevice::new(id, audio.clone())).find(|d| {
            // With two channels somebody set it up as a plain speaker, and the motors cannot be reached.
            d.name().is_ok_and(|n| belongs(&n)) && d.format().is_ok_and(|(s, _)| s.channels == Some(CHANNELS as i32))
        })?;
        let speaker = !audio.default_playback_device().name().is_ok_and(|n| belongs(&n));
        let spec = AudioSpec { freq: Some(dsp::RATE as i32), channels: Some(CHANNELS as i32), format: Some(AudioFormat::f32_sys()) };
        let (orders, inbox) = sync_channel(64);
        let hands = Hands { bank, inbox, notes: vec![], shakes: vec![], take: 0 };
        let stream = device.open_playback_stream_with_callback(&spec, hands).map_err(|e| log::warn!("no sound on the gamepad: {e}")).ok()?;
        stream.resume().ok()?;
        log::info!("sound and fine vibration through the gamepad");
        Some(Self { stream, orders, left: false, speaker })
    }
    pub fn order(&self, o: Order) {
        let _ = self.orders.try_send(o);
    }
    pub fn hear(&mut self, s: Sfx, volume: f32) {
        if self.speaker && in_hand(s) && volume > 0.0 {
            self.order(Order::Play(s, volume));
        }
        if let Some(shake) = Shake::of(s, self.left) {
            self.left = !self.left;
            self.order(Order::Shake(shake));
        }
    }
}
impl Drop for Pad {
    fn drop(&mut self) {
        // As for `Output`: the callback goes before its data does.
        unsafe { sdl3::sys::audio::SDL_SetAudioStreamGetCallback(self.stream.raw(), None, std::ptr::null_mut()) };
    }
}

/// The callback side.
struct Hands {
    bank: Arc<Bank>,
    inbox: Receiver<Order>,
    notes: Vec<Note>,
    shakes: Vec<(Shake, f32, f32)>,
    take: usize,
}
struct Note {
    cue: Cue,
    take: usize,
    at: Playhead,
    gain: f32,
}

impl Hands {
    fn receive(&mut self) {
        while let Ok(o) = self.inbox.try_recv() {
            match o {
                Order::Play(s, volume) => {
                    let cue = Cue::Game(s);
                    self.take += 1;
                    if let Some(takes) = self.bank.cue(cue) && self.notes.len() < 8 {
                        // The speaker is small: what sits quietly in the mix has to come forward.
                        let gain = (cue.mix().gain * 1.8).min(1.0) * volume;
                        self.notes.push(Note { cue, take: self.take % takes.len(), at: Playhead::START, gain });
                    }
                }
                Order::Shake(s) if self.shakes.len() < 12 => self.shakes.push((s, 0.0, 0.0)),
                Order::Shake(_) => {}
            }
        }
    }
    fn fill(&mut self, out: &mut [[f32; CHANNELS]; dsp::BLOCK]) {
        self.receive();
        *out = [[0.0; CHANNELS]; dsp::BLOCK];
        let mut block = [[0.0; 2]; dsp::BLOCK];
        let bank = &self.bank;
        self.notes.retain_mut(|n| {
            let sample: Option<&Sample> = bank.cue(n.cue).and_then(|t| t.get(n.take));
            let Some(sample) = sample else { return false };
            let goes_on = sample.read(&mut n.at, 1.0, &mut block);
            for (o, b) in out.iter_mut().zip(&block) {
                // Its speaker is one: both sides of the sound go to it.
                let x = (b[0] + b[1]) * 0.5 * n.gain;
                (o[0], o[1]) = (o[0] + x, o[1] + x);
            }
            goes_on
        });
        self.shakes.retain_mut(|(s, t, phase)| {
            for o in out.iter_mut() {
                let k = (*t / s.seconds).min(1.0);
                // A short rise, or it would click.
                let level = (*t / 0.003).min(1.0) * (1.0 - k).powf(1.4);
                let x = (*phase * std::f32::consts::TAU).sin() * level;
                (o[2], o[3]) = (o[2] + x * s.force[0], o[3] + x * s.force[1]);
                *phase = (*phase + (s.pitch.0 + (s.pitch.1 - s.pitch.0) * k) / dsp::RATE).fract();
                *t += 1.0 / dsp::RATE;
            }
            *t < s.seconds
        });
        out.iter_mut().flatten().for_each(|x| *x = x.clamp(-1.0, 1.0));
    }
}
impl AudioCallback<f32> for Hands {
    fn callback(&mut self, stream: &mut AudioStream, requested: i32) {
        let mut left = requested.max(0) as usize;
        let mut block = [[0.0; CHANNELS]; dsp::BLOCK];
        // SDL keeps what a whole block has too much.
        while left > 0 {
            self.fill(&mut block);
            if stream.put_data_f32(block.as_flattened()).is_err() {
                return;
            }
            left = left.saturating_sub(dsp::BLOCK * CHANNELS);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hands() -> (Hands, SyncSender<Order>) {
        let (orders, inbox) = sync_channel(64);
        let bank = Bank::in_background();
        while bank.cue(Cue::Game(Sfx::Gem)).is_none() {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        (Hands { bank, inbox, notes: vec![], shakes: vec![], take: 0 }, orders)
    }
    /// Level of the speaker and of both grips over that time.
    fn listen(h: &mut Hands, seconds: f32) -> [f32; 3] {
        let (mut sum, mut block) = ([0.0f32; 3], [[0.0; CHANNELS]; dsp::BLOCK]);
        for _ in 0..(seconds * dsp::RATE) as usize / dsp::BLOCK {
            h.fill(&mut block);
            for f in &block {
                assert!(f.iter().all(|x| x.is_finite() && x.abs() <= 1.0) && f[0] == f[1]);
                sum = [sum[0].max(f[1].abs()), sum[1].max(f[2].abs()), sum[2].max(f[3].abs())];
            }
        }
        sum
    }

    #[test]
    fn sound_and_vibration_keep_to_their_channels_and_end() {
        let (mut h, orders) = hands();
        assert_eq!(listen(&mut h, 0.1), [0.0; 3]);
        orders.send(Order::Play(Sfx::Gem, 1.0)).unwrap();
        let [speaker, l, r] = listen(&mut h, 0.3);
        assert!(speaker > 0.05 && l == 0.0 && r == 0.0, "{speaker}");
        listen(&mut h, 8.0);
        orders.send(Order::Shake(Shake::rumble(0.7, 0.2))).unwrap();
        let [speaker, l, r] = listen(&mut h, 0.2);
        assert!(speaker == 0.0 && l > 0.3 && l == r, "{speaker} {l}");
        listen(&mut h, 0.3);
        assert!(h.notes.is_empty() && h.shakes.is_empty());
        assert_eq!(listen(&mut h, 0.1), [0.0; 3]);
    }

    #[test]
    fn steps_alternate_between_the_hands_and_a_crowd_does_not_overload() {
        let (mut h, orders) = hands();
        orders.send(Order::Shake(Shake::of(Sfx::StepStone, true).unwrap())).unwrap();
        let [_, l, r] = listen(&mut h, 0.1);
        assert!(l > r * 2.0 && r > 0.0);
        (0..60).for_each(|_| orders.send(Order::Shake(Shake::rumble(1.0, 1.0))).unwrap());
        listen(&mut h, 0.5);
        assert!(h.shakes.len() <= 12);
    }

    #[test]
    fn the_gamepad_is_known_by_its_name() {
        for name in ["Speakers (DualSense Wireless Controller)", "Altavoces (Wireless Controller)", "DualSense wireless controller (PS5) Analog Surround 4.0"] {
            assert!(belongs(name), "{name}");
        }
        assert!(!belongs("Speakers (Realtek High Definition Audio)") && !belongs("Headphones (WH-1000XM4)"));
    }
}
