//! The mixer: pulls every source together block by block. Runs inside the audio callback, so it never locks or allocates.
use super::{
    ambience::{Ambience, Surroundings},
    bank::Bank,
    dsp::*,
    sfx::Cue,
    shots::Shots,
};
use crate::{
    music::Player,
    types::{Sfx, Vec3},
    voice::Line,
};
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
    mpsc::Receiver,
};

/// State the game overwrites at will; the engine reads the latest value every block.
pub struct Controls {
    volumes: [AtomicU32; 2],
    ears: [AtomicU32; 6],
    indoors: AtomicBool,
    /// Position of the closest water and fire; not a number when there is none.
    sources: [AtomicU32; 6],
}
impl Default for Controls {
    fn default() -> Self {
        let c = Self { volumes: Default::default(), ears: Default::default(), indoors: Default::default(), sources: Default::default() };
        c.set_surroundings(&Surroundings::default());
        c.set_volumes(0.8, 0.9);
        c.set_listener(Vec3::ZERO, Vec3::X);
        c
    }
}
impl Controls {
    pub fn set_volumes(&self, music: f32, sfx: f32) {
        for (slot, v) in self.volumes.iter().zip([music, sfx]) {
            slot.store(v.clamp(0.0, 1.0).to_bits(), Relaxed);
        }
    }
    pub fn set_listener(&self, pos: Vec3, right: Vec3) {
        if pos.is_finite() && right.is_finite() {
            for (slot, v) in self.ears.iter().zip(pos.to_array().into_iter().chain(right.to_array())) {
                slot.store(v.to_bits(), Relaxed);
            }
        }
    }
    pub fn set_surroundings(&self, s: &Surroundings) {
        self.indoors.store(s.indoors, Relaxed);
        let places = [s.water, s.fire].map(|p| p.unwrap_or(Vec3::NAN).to_array());
        for (slot, v) in self.sources.iter().zip(places.into_iter().flatten()) {
            slot.store(v.to_bits(), Relaxed);
        }
    }
    fn surroundings(&self) -> Surroundings {
        let v = |i: usize| f32::from_bits(self.sources[i].load(Relaxed));
        let place = |i: usize| Some(Vec3::new(v(i), v(i + 1), v(i + 2))).filter(|p| p.is_finite());
        Surroundings { indoors: self.indoors.load(Relaxed), water: place(0), fire: place(3) }
    }
    fn volumes(&self) -> [f32; 2] {
        // Squared: the slider feels even to the ear.
        std::array::from_fn(|i| f32::from_bits(self.volumes[i].load(Relaxed)).powi(2))
    }
    fn ears(&self) -> [Vec3; 2] {
        let v = |i: usize| f32::from_bits(self.ears[i].load(Relaxed));
        [Vec3::new(v(0), v(1), v(2)), Vec3::new(v(3), v(4), v(5))]
    }
}

/// One-shot requests, in order.
#[derive(Clone, Copy, Debug)]
pub enum Command {
    Play(Sfx, Vec3),
    /// The same with a loudness and a speed of its own.
    Knock(Sfx, Vec3, f32, f32),
    Say(Line, Vec3),
    /// Restarts from silence after the app returns to the foreground.
    FadeIn,
}

pub struct Engine {
    bank: Arc<Bank>,
    controls: Arc<Controls>,
    commands: Receiver<Command>,
    music: Player,
    shots: Shots,
    ambience: Ambience,
    space: Reverb,
    limiter: Limiter,
    /// Smoothed music gain (with ducking), effects gain and fade-in.
    gains: [f32; 2],
    fade: f32,
    around: Surroundings,
    ready: Block,
    ready_at: usize,
}

/// Effects sit above the music when both sliders are at the same place.
const WORLD_GAIN: f32 = 1.9;
const MUSIC_GAIN: f32 = 1.25;
/// Where the game happens. The music brings its own hall.
pub const OUTDOORS: Room = Room { seconds: 0.7, damping_hz: 4_500.0, pre_delay_ms: 12.0 };
pub const TEMPLE: Room = Room { seconds: 4.2, damping_hz: 4_200.0, pre_delay_ms: 30.0 };
const OUTDOOR_WET: f32 = 0.16;
const INDOOR_WET: f32 = 0.62;

impl Engine {
    pub fn new(bank: Arc<Bank>, music: Player, controls: Arc<Controls>, commands: Receiver<Command>) -> Self {
        Self {
            bank,
            controls,
            commands,
            music,
            shots: Shots::new(),
            ambience: Ambience::new(),
            space: Reverb::new(OUTDOORS),
            limiter: Limiter::new(),
            gains: [0.0; 2],
            fade: 0.0,
            around: Surroundings::default(),
            ready: SILENCE,
            ready_at: BLOCK,
        }
    }

    /// Fills interleaved stereo of any length.
    pub fn fill(&mut self, out: &mut [f32]) {
        for o in out.as_chunks_mut::<2>().0 {
            if self.ready_at == BLOCK {
                self.ready = self.block();
                self.ready_at = 0;
            }
            *o = self.ready[self.ready_at];
            self.ready_at += 1;
        }
    }

    fn block(&mut self) -> Block {
        self.obey();
        let mut music = SILENCE;
        self.music.fill(music.as_flattened_mut());

        let (mut world, mut space) = (SILENCE, SILENCE);
        self.ambience.run(&self.around, &self.bank, &mut self.shots, &mut world);
        self.shots.run(&self.bank, &mut world, &mut space);
        let inside = self.ambience.inside;
        self.space.run(&space, &mut world, OUTDOOR_WET + (INDOOR_WET - OUTDOOR_WET) * inside);

        let mut out = self.balance(&music, &world);
        self.limiter.run(&mut out);
        out
    }

    /// Takes in what the game asked for since the last block.
    fn obey(&mut self) {
        let around = self.controls.surroundings();
        if around.indoors != self.around.indoors {
            self.space.shape(if around.indoors { TEMPLE } else { OUTDOORS });
        }
        self.around = around;
        [self.shots.ears.pos, self.shots.ears.right] = self.controls.ears();
        while let Ok(c) = self.commands.try_recv() {
            match c {
                Command::Play(s, at) => self.shots.play(&self.bank, Cue::Game(s), at, 1.0, 1.0),
                Command::Knock(s, at, gain, rate) => self.shots.play(&self.bank, Cue::Game(s), at, gain, rate),
                Command::Say(line, at) => self.shots.say(line, at),
                Command::FadeIn => self.fade = 0.0,
            }
        }
    }

    /// Applies volumes, ducking and the fade-in, all without steps.
    fn balance(&mut self, music: &Block, world: &Block) -> Block {
        let [music_volume, world_volume] = self.controls.volumes();
        let goal = [music_volume * MUSIC_GAIN * (1.0 - self.shots.duck()), world_volume * WORLD_GAIN];
        let (from, fade_from) = (self.gains, self.fade);
        for (g, goal) in self.gains.iter_mut().zip(goal) {
            *g += (goal - *g) * block_rate(0.03);
        }
        self.fade = (self.fade + BLOCK as f32 / RATE / 0.4).min(1.0);
        std::array::from_fn(|i| {
            let k = i as f32 / BLOCK as f32;
            let fade = fade_from + (self.fade - fade_from) * k;
            let m = (from[0] + (self.gains[0] - from[0]) * k) * fade;
            let w = (from[1] + (self.gains[1] - from[1]) * k) * fade;
            [music[i][0] * m + world[i][0] * w, music[i][1] * m + world[i][1] * w]
        })
    }
}
