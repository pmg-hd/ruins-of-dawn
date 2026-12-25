//! Plays the score: decks that sequence songs, the voices they share and the transitions between tracks.
use super::{bank::Bank, dsp::*, instruments::Inst, sample::Playhead, score::Note, themes::MUSIC};
use crate::types::Music;

const VOICES: usize = 80;
/// Above this many, the quietest voice is asked to leave so that a slot is always free.
const CROWD: usize = 68;
const DECKS: usize = 3;
const BLOCK_SECS: f32 = BLOCK as f32 / RATE;
/// How long a fight must have been over before its music gives way.
const LULL: f32 = 2.5;

/// Dry signal and effect sends of the orchestra.
pub struct Buses {
    pub dry: Block,
    pub hall: Block,
    pub chorus: Block,
}

/// Loudness trim that puts every track at its place: calm themes under the action ones.
fn track_gain(m: Music) -> f32 {
    match m {
        Music::None => 0.0,
        Music::Title => 1.45,
        Music::Explore => 1.40,
        Music::Temple => 1.55,
        Music::Combat => 1.05,
        Music::Boss => 1.0,
        Music::Victory => 1.25,
    }
}

fn is_fight(m: Music) -> bool {
    matches!(m, Music::Combat | Music::Boss)
}

#[derive(Clone, Copy)]
struct Deck {
    track: Music,
    /// Position in beats.
    at: f64,
    next: usize,
    gain: f32,
    goal: f32,
    /// Gain change per block.
    slope: f32,
}
impl Deck {
    const IDLE: Self = Self { track: Music::None, at: 0.0, next: 0, gain: 0.0, goal: 0.0, slope: 0.0 };
    fn fade(&mut self, goal: f32, secs: f32) {
        self.goal = goal;
        self.slope = BLOCK_SECS / secs.max(BLOCK_SECS);
    }
}

#[derive(Clone, Copy)]
struct Voice {
    on: bool,
    deck: usize,
    inst: Inst,
    key: u8,
    pos: Playhead,
    step: f32,
    /// Blocks before it starts (human timing), and before it is released.
    wait: u32,
    hold: u32,
    gain: Frame2,
    send: f32,
    chorus: bool,
    env: f32,
    attacking: bool,
    rise: f32,
    settle: f32,
    sustain: f32,
    fall: f32,
    tone: f32,
    filter: [OnePole; 2],
    vibrato: f32,
    age: f32,
}
impl Voice {
    const OFF: Self = Self {
        on: false,
        deck: 0,
        inst: Inst::Piano,
        key: 0,
        pos: Playhead::START,
        step: 1.0,
        wait: 0,
        hold: 0,
        gain: [0.0; 2],
        send: 0.0,
        chorus: false,
        env: 0.0,
        attacking: false,
        rise: 0.0,
        settle: 0.0,
        sustain: 1.0,
        fall: 0.0,
        tone: 1.0,
        filter: [OnePole::ZERO; 2],
        vibrato: 0.0,
        age: 0.0,
    };

    /// Advances the envelope by one block. Returns false when the voice has died away.
    fn advance(&mut self) -> bool {
        self.age += BLOCK_SECS;
        if self.hold == 0 {
            self.env *= self.fall;
        } else {
            self.hold -= 1;
            if self.attacking {
                self.env += self.rise;
                if self.env >= 1.0 {
                    self.env = 1.0;
                    self.attacking = false;
                }
            } else {
                self.env += (self.sustain - self.env) * self.settle;
            }
        }
        self.env > 6e-4
    }

    fn release_now(&mut self) {
        self.hold = 0;
        self.fall = 0.35;
    }
}

pub struct Orchestra {
    decks: [Deck; DECKS],
    live: usize,
    wanted: Music,
    lull: f32,
    /// Section where each track was left, to resume it there.
    marks: [f32; MUSIC.len()],
    voices: [Voice; VOICES],
    rng: Rng,
}

impl Orchestra {
    pub fn new() -> Self {
        Self {
            decks: [Deck::IDLE; DECKS],
            live: 0,
            wanted: Music::None,
            lull: 0.0,
            marks: [0.0; MUSIC.len()],
            voices: [Voice::OFF; VOICES],
            rng: Rng::new(5),
        }
    }

    pub fn request(&mut self, m: Music) {
        self.wanted = m;
    }
    /// The next time `m` starts, it does so from `beat`.
    pub fn seek(&mut self, m: Music, beat: f32) {
        self.marks[m as usize] = beat;
    }
    #[cfg(test)]
    pub fn playing(&self) -> Music {
        self.decks[self.live].track
    }
    fn active_voices(&self) -> usize {
        self.voices.iter().filter(|v| v.on).count()
    }

    pub fn run(&mut self, bank: &Bank, out: &mut Buses) {
        self.steer(bank);
        for d in 0..DECKS {
            self.sequence(d, bank);
        }
        let before = self.decks.map(|d| d.gain);
        for d in &mut self.decks {
            d.gain = if d.gain < d.goal { (d.gain + d.slope).min(d.goal) } else { (d.gain - d.slope).max(d.goal) };
        }
        let after = self.decks.map(|d| d.gain);
        for v in self.voices.iter_mut().filter(|v| v.on) {
            v.on = play(v, bank, before[v.deck], after[v.deck], out);
        }
        for (i, d) in self.decks.iter_mut().enumerate() {
            if d.track != Music::None && d.goal == 0.0 && d.gain == 0.0 {
                *d = Deck::IDLE;
                self.voices.iter_mut().filter(|v| v.deck == i).for_each(|v| v.on = false);
            }
        }
    }

    /// Changes track on a musical boundary: fights enter on the next beat, calm music on the next bar.
    fn steer(&mut self, bank: &Bank) {
        let live = self.decks[self.live];
        if self.wanted == live.track && live.goal > 0.0 || self.wanted == Music::None && live.goal == 0.0 {
            self.lull = 0.0;
            return;
        }
        if self.wanted != Music::None && bank.playable(self.wanted).is_none() {
            return;
        }
        let calms_down = is_fight(live.track) && matches!(self.wanted, Music::Explore | Music::Temple);
        if calms_down {
            self.lull += BLOCK_SECS;
            if self.lull < LULL {
                return;
            }
        }
        if let Some(song) = bank.playable(live.track).filter(|_| live.goal > 0.0) {
            let grid = if is_fight(self.wanted) { 1.0 } else { song.meter as f64 };
            let next = live.at + (BLOCK_SECS / song.beat_secs()) as f64;
            if (live.at / grid) as u64 == (next / grid) as u64 {
                return;
            }
            if matches!(live.track, Music::Explore | Music::Temple) {
                self.marks[live.track as usize] =
                    song.sections.iter().copied().filter(|&s| s as f64 <= live.at).fold(0.0, f32::max);
            }
        }
        self.lull = 0.0;
        self.change_track(bank);
    }

    fn change_track(&mut self, bank: &Bank) {
        let (fade_out, fade_in) = match self.wanted {
            Music::Combat | Music::Boss => (0.6, 0.0),
            Music::Victory | Music::Title => (1.4, 0.0),
            Music::None => (1.6, 0.0),
            Music::Explore | Music::Temple => (3.2, 1.6),
        };
        self.decks[self.live].fade(0.0, fade_out);
        if self.wanted == Music::None {
            return;
        }
        // An idle deck if there is one, otherwise the most faded.
        let free = (0..DECKS).min_by(|&a, &b| self.decks[a].gain.total_cmp(&self.decks[b].gain)).unwrap_or(0);
        self.voices.iter_mut().filter(|v| v.deck == free).for_each(|v| v.on = false);
        let at = self.marks[self.wanted as usize];
        let mut deck = Deck { track: self.wanted, at: at as f64, next: first_note(bank, self.wanted, at), ..Deck::IDLE };
        deck.fade(track_gain(self.wanted), fade_in);
        if fade_in == 0.0 {
            deck.gain = deck.goal;
        }
        self.decks[free] = deck;
        self.live = free;
    }

    /// Starts the notes of deck `d` that fall inside this block.
    fn sequence(&mut self, d: usize, bank: &Bank) {
        let deck = self.decks[d];
        let Some(song) = bank.playable(deck.track).filter(|s| !s.notes.is_empty()) else { return };
        let end = deck.at + (BLOCK_SECS / song.beat_secs()) as f64;
        let mut next = deck.next;
        while let Some(n) = song.notes.get(next).filter(|n| (n.at as f64) < end) {
            self.start(d, bank, n, song.beat_secs());
            next += 1;
        }
        let deck = &mut self.decks[d];
        (deck.at, deck.next) = (end, next);
        if end >= song.beats as f64 {
            deck.at = song.loop_from as f64 + end - song.beats as f64;
            deck.next = first_note(bank, deck.track, song.loop_from);
        }
    }

    fn start(&mut self, deck: usize, bank: &Bank, n: &Note, beat_secs: f32) {
        let patch = n.inst.patch();
        let Some(sample) = bank.zone(n.inst, n.key) else { return };
        if self.active_voices() > CROWD {
            let quietest =
                self.voices.iter_mut().filter(|v| v.on && v.hold > 0).min_by(|a, b| a.loudness().total_cmp(&b.loudness()));
            quietest.into_iter().for_each(Voice::release_now);
        }
        let Some(slot) = self.voices.iter_mut().find(|v| !v.on) else { return };
        let drum = patch.timbre.is_drum();
        let blocks = |secs: f32| (secs / BLOCK_SECS).max(1.0);
        let vel = n.vel * self.rng.range(0.94, 1.0);
        let level = patch.gain * vel.powf(1.6);
        // Wide instruments spread their register from left to right.
        let spread = if matches!(n.inst, Inst::Piano | Inst::Harp) { (n.key as f32 - 64.0) / 60.0 } else { 0.0 };
        let [l, r] = pan(patch.pan + spread);
        let secs = (n.len * beat_secs).max(0.03);
        let attack = patch.attack.min(secs * 0.4);
        *slot = Voice {
            on: true,
            deck,
            inst: n.inst,
            key: n.key,
            pos: if patch.attack > 0.0 {
                Playhead::at(self.rng.bits() as usize % sample.frames().max(1))
            } else {
                Playhead::START
            },
            step: if drum { cents(self.rng.signed() * 25.0) } else { key_hz(n.key as f32) / sample.hz },
            wait: if drum { 0 } else { self.rng.bits() % 5 },
            hold: blocks(secs) as u32,
            gain: [l * level, r * level],
            send: patch.reverb,
            chorus: patch.chorus,
            env: if attack == 0.0 { 1.0 } else { 0.0 },
            attacking: attack > 0.0,
            rise: 1.0 / blocks(attack),
            settle: 1.0 - (-1.0 / blocks(patch.decay)).exp(),
            sustain: patch.sustain,
            fall: (-6.9 / blocks(patch.release * 2.0)).exp(),
            tone: OnePole::coef(patch.tone * (0.2 + 0.8 * vel * vel)),
            filter: [OnePole::ZERO; 2],
            vibrato: patch.vibrato,
            age: 0.0,
        };
    }
}

impl Voice {
    fn loudness(&self) -> f32 {
        self.env * (self.gain[0] + self.gain[1])
    }
}

fn first_note(bank: &Bank, m: Music, beat: f32) -> usize {
    bank.playable(m).map_or(0, |s| s.notes.partition_point(|n| n.at < beat - 1e-3))
}

/// Mixes one block of `v`; the deck gain ramps from `g0` to `g1`.
fn play(v: &mut Voice, bank: &Bank, g0: f32, g1: f32, out: &mut Buses) -> bool {
    if v.wait > 0 {
        v.wait -= 1;
        return true;
    }
    let Some(sample) = bank.zone(v.inst, v.key) else { return false };
    // Vibrato grows after the attack, as a player would do it.
    let depth = v.vibrato * ((v.age - 0.18) / 0.5).clamp(0.0, 1.0);
    let bend = if depth > 0.0 { cents(depth * (std::f32::consts::TAU * 5.3 * v.age).sin()) } else { 1.0 };
    let from = v.env * g0;
    let alive = v.advance();
    let to = v.env * g1;
    let mut x = SILENCE;
    let more = sample.read(&mut v.pos, v.step * bend, &mut x);
    let slope = (to - from) / BLOCK as f32;
    let dry = if v.chorus { &mut out.chorus } else { &mut out.dry };
    for (i, ((x, dry), hall)) in x.iter().zip(dry).zip(&mut out.hall).enumerate() {
        let g = from + slope * i as f32;
        for c in 0..2 {
            let y = v.filter[c].low(x[c], v.tone) * g * v.gain[c];
            dry[c] += y;
            hall[c] += y * v.send;
        }
    }
    alive && more
}
