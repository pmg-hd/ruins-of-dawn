//! One-shot sounds placed in the world around the listener.
use super::{
    bank::Bank,
    dsp::*,
    sample::{Playhead, read_recording},
    sfx::{Cue, Mix},
};
use crate::{
    types::{Sfx, Vec3},
    voice::Line,
};

const SHOTS: usize = 32;
/// Above this many, the quietest one fades out to keep a slot free.
const CROWD: usize = 26;
/// Copies of the same sound that may overlap.
const COPIES: usize = 4;
/// The same sound twice within this time is a single sound.
const ECHO: f32 = 0.022;
/// Notes a quick run of gems climbs, in semitones.
const GEM_SCALE: [f32; 8] = [0.0, 2.0, 4.0, 7.0, 9.0, 12.0, 14.0, 16.0];
const GEM_RUN: f32 = 1.6;

#[derive(Clone, Copy)]
pub struct Listener {
    pub pos: Vec3,
    pub right: Vec3,
}

/// Kaia's lines; they come much louder than the effects.
const SPEECH: Mix = Mix { gain: 0.42, reach: Some(8.0), reverb: 0.8, duck: 0.0, wander: 0.0 };

#[derive(Clone, Copy)]
enum Source {
    Cue(Cue, usize),
    Line(Line),
}
impl Source {
    fn read(&self, bank: &Bank, pos: &mut Playhead, step: f32, out: &mut Block) -> bool {
        match self {
            Self::Cue(cue, variant) => bank.cue(*cue).and_then(|v| v.get(*variant)).is_some_and(|s| s.read(pos, step, out)),
            Self::Line(l) => read_recording(l.pcm, pos, step, out),
        }
    }
    fn is(&self, cue: Cue) -> bool {
        matches!(self, Self::Cue(c, _) if *c == cue)
    }
}

#[derive(Clone, Copy)]
struct Shot {
    on: bool,
    dying: bool,
    source: Source,
    mix: Mix,
    at: Vec3,
    pos: Playhead,
    step: f32,
    gain: Frame2,
    send: f32,
    filter: OnePole,
    age: f32,
}
impl Shot {
    const OFF: Self = Self {
        on: false,
        dying: false,
        source: Source::Cue(Cue::Drip, 0),
        mix: SPEECH,
        at: Vec3::ZERO,
        pos: Playhead::START,
        step: 1.0,
        gain: [0.0; 2],
        send: 0.0,
        filter: OnePole::ZERO,
        age: 0.0,
    };
}

/// What the listener hears of a sound at some place.
pub struct Heard {
    pub gain: Frame2,
    send: f32,
    /// Low-pass coefficient: air dulls distant sounds.
    tone: f32,
}

pub fn hear(mix: &Mix, at: Vec3, ears: &Listener) -> Heard {
    let Some(reach) = mix.reach else { return Heard { gain: [mix.gain; 2], send: mix.gain * mix.reverb, tone: 1.0 } };
    let d = at - ears.pos;
    let dist = d.length();
    let far = (dist / reach).max(1.0);
    let near = far.powf(-1.4) * (1.0 - (far - 6.0) / 3.0).clamp(0.0, 1.0);
    let side = d.dot(ears.right) / dist.max(2.0) * 0.8;
    let [l, r] = pan(side);
    // The echo of a distant sound fades less than the sound itself.
    let send = mix.gain * mix.reverb * near.powf(0.7);
    Heard { gain: [l * near * mix.gain, r * near * mix.gain], send, tone: OnePole::coef(20_000.0 / (0.8 + 0.2 * far * far)) }
}

pub struct Shots {
    shots: [Shot; SHOTS],
    pub ears: Listener,
    rng: Rng,
    last_variant: usize,
    gem_step: usize,
    gem_age: f32,
    duck: f32,
    duck_hold: f32,
}

impl Shots {
    pub fn new() -> Self {
        Self {
            shots: [Shot::OFF; SHOTS],
            ears: Listener { pos: Vec3::ZERO, right: Vec3::X },
            rng: Rng::new(9),
            last_variant: 0,
            gem_step: 0,
            gem_age: 99.0,
            duck: 0.0,
            duck_hold: 0.0,
        }
    }

    /// `gain` and `rate` change how loud and how fast it is, 1 as recorded.
    pub fn play(&mut self, bank: &Bank, cue: Cue, at: Vec3, gain: f32, rate: f32) {
        let Some(variants) = bank.cue(cue) else { return };
        let mut mix = cue.mix();
        mix.gain *= gain;
        let heard = hear(&mix, at, &self.ears);
        let audible = heard.gain[0].max(heard.gain[1]) > 0.002;
        if !audible || self.shots.iter().any(|s| s.on && s.source.is(cue) && s.age < ECHO) {
            return;
        }
        self.make_room(cue);
        // Never the same variant twice in a row.
        let mut variant = self.rng.bits() as usize % variants.len();
        if variant == self.last_variant {
            variant = (variant + 1) % variants.len();
        }
        self.last_variant = variant;
        let semitones = self.rng.signed() * mix.wander / 100.0 + self.gem_run(cue);
        self.start(Source::Cue(cue, variant), mix, (semitones / 12.0).exp2() * rate, at);
        let near = (heard.gain[0] + heard.gain[1]) / (2.0 * mix.gain);
        if mix.duck * near > self.duck {
            self.duck = mix.duck * near;
            self.duck_hold = 0.25;
        }
    }

    /// Kaia has one mouth: a new line cuts off the previous one.
    pub fn say(&mut self, line: Line, at: Vec3) {
        self.shots.iter_mut().filter(|s| matches!(s.source, Source::Line(_))).for_each(|s| s.dying = true);
        self.start(Source::Line(line), Mix { gain: SPEECH.gain * line.gain, ..SPEECH }, line.rate, at);
    }

    fn start(&mut self, source: Source, mix: Mix, step: f32, at: Vec3) {
        let heard = hear(&mix, at, &self.ears);
        if let Some(slot) = self.shots.iter_mut().find(|s| !s.on) {
            *slot = Shot { on: true, source, mix, at, step, gain: heard.gain, send: heard.send, ..Shot::OFF };
        }
    }

    fn gem_run(&mut self, cue: Cue) -> f32 {
        if cue != Cue::Game(Sfx::Gem) {
            return 0.0;
        }
        self.gem_step = if self.gem_age < GEM_RUN { (self.gem_step + 1).min(GEM_SCALE.len() - 1) } else { 0 };
        self.gem_age = 0.0;
        GEM_SCALE[self.gem_step]
    }

    fn make_room(&mut self, cue: Cue) {
        let copies = self.shots.iter().filter(|s| s.on && !s.dying && s.source.is(cue)).count();
        if copies >= COPIES {
            let oldest =
                self.shots.iter_mut().filter(|s| s.on && !s.dying && s.source.is(cue)).max_by(|a, b| a.age.total_cmp(&b.age));
            oldest.into_iter().for_each(|s| s.dying = true);
        } else if self.active() >= CROWD {
            let level = |s: &Shot| s.gain[0] + s.gain[1];
            let quietest = self.shots.iter_mut().filter(|s| s.on && !s.dying).min_by(|a, b| level(a).total_cmp(&level(b)));
            quietest.into_iter().for_each(|s| s.dying = true);
        }
    }

    pub fn active(&self) -> usize {
        self.shots.iter().filter(|s| s.on).count()
    }

    /// How far the music should step back right now, 0..1.
    pub fn duck(&self) -> f32 {
        self.duck
    }

    pub fn run(&mut self, bank: &Bank, dry: &mut Block, space: &mut Block) {
        let secs = BLOCK as f32 / RATE;
        self.gem_age += secs;
        self.duck_hold -= secs;
        if self.duck_hold < 0.0 {
            self.duck *= 1.0 - block_rate(0.45);
        }
        for s in self.shots.iter_mut().filter(|s| s.on) {
            let heard = hear(&s.mix, s.at, &self.ears);
            let goal = if s.dying { [0.0; 2] } else { heard.gain };
            let goal_send = if s.dying { 0.0 } else { heard.send };
            // Follows a moving listener without zipper noise.
            let ease = if s.dying { 1.0 } else { 0.1 };
            let to = [s.gain[0] + (goal[0] - s.gain[0]) * ease, s.gain[1] + (goal[1] - s.gain[1]) * ease];
            let to_send = s.send + (goal_send - s.send) * ease;
            let mut x = SILENCE;
            let more = s.source.read(bank, &mut s.pos, s.step, &mut x);
            for (i, ((x, dry), space)) in x.iter().zip(dry.iter_mut()).zip(space.iter_mut()).enumerate() {
                let k = i as f32 / BLOCK as f32;
                let y = if heard.tone < 0.93 { s.filter.low(x[0], heard.tone) } else { x[0] };
                let send = y * (s.send + (to_send - s.send) * k);
                for c in 0..2 {
                    dry[c] += y * (s.gain[c] + (to[c] - s.gain[c]) * k);
                    space[c] += send;
                }
            }
            s.gain = to;
            s.send = to_send;
            s.age += secs;
            s.on = more && !s.dying;
        }
    }
}
