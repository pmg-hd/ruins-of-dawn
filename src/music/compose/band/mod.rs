//! The orchestra, one note at a time. The concert instruments are Tono synthesis graphs; the ones that the levels brought along are built from
//! the oscillators of `tone`, where pitch, level and colour can move together.
mod blown;
mod bowed;
#[cfg(test)]
pub(crate) mod check;
mod drums;
mod graph;
mod habits;
mod held;
mod plucked;
mod struck;
mod tone;

use graph::{env, mode, mul, strike};
use tone::Expression;
use tono_core::{
    catalog::Voice,
    dsl::{Node, SoundDoc},
};

pub const RATE: u32 = 48_000;

/// Recordings are found by their notes, and the luck of a note depends on the place of its instrument: new ones go to the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Inst {
    Piano,
    Harp,
    Pizzicato,
    Bass,
    Celesta,
    /// Small bright bells.
    Chime,
    /// Singing bowls of the temple.
    Bell,
    Strings,
    /// Short, accented strings for ostinatos.
    Spiccato,
    /// Nervous bowing on one note.
    Tremolo,
    Choir,
    Pad,
    Flute,
    Horn,
    /// Trumpets and trombones at full voice.
    Brass,
    Timpani,
    Taiko,
    MidDrum,
    HighDrum,
    FrameDrum,
    Rim,
    Shaker,
    Heart,
    Gong,
    Cymbal,
    /// Rolled cymbal that grows for `SWELL_SECS` and is choked at its peak.
    Swell,

    /// Nylon strings.
    Guitar,
    Oud,
    /// Long-necked lute with steel strings.
    Saz,
    /// Renaissance lute.
    Lute,
    /// Jazz bass, plucked.
    Upright,
    /// Harp harmonics, written where they sound.
    Flageolet,
    JawHarp,
    /// Hammered dulcimer.
    Santur,
    Kalimba,
    Marimba,
    /// Steel tongue drum, close to a steel pan.
    TongueDrum,
    /// Hollow log, tuned.
    SlitDrum,
    TubularBell,
    ElectricPiano,
    Fiddle,
    HurdyGurdy,
    BowedMetal,
    /// Glass harmonica.
    Glass,
    Organ,
    /// Accordion.
    SqueezeBox,
    /// Reed flute.
    Ney,
    Duduk,
    /// Clay flute.
    Ocarina,
    /// Transverse flute of wood.
    WoodFlute,
    Recorder,
    /// Low register of a clarinet.
    Chalumeau,
    /// Muted trumpet and trombone; opens with a wah when loud.
    MuteBrass,
    LowBrass,
    /// Goblet drum with jingles: 60 deep, 61 edge, 62 soft edge, 63 slap, 64 jingles, 65 shake.
    HandDrum,
    /// 60 middle, 61 edge, 62 with a buzzing string.
    BigFrame,
    /// 60 open, 61 rim, 62 flam, 63 roll, 64 without snares.
    FieldDrum,
    /// 60 forward, 61 back, 62 trembling.
    SeedRattle,
    /// 60 three seconds, 61 one.
    RainStick,
    /// 60 blow, 61 rebound, 62 dull plate, 63 chain.
    Anvil,
    /// 60 tap, 61 sweep, 62 accent, 63 slow circle.
    Brushes,
}
use Inst::*;

pub const SWELL_SECS: f32 = 1.6;

impl Inst {
    pub const ALL: [Inst; 61] = [
        Piano, Harp, Pizzicato, Bass, Celesta, Chime, Bell, Strings, Spiccato, Tremolo, Choir, Pad, Flute, Horn, Brass, Timpani, Taiko, MidDrum,
        HighDrum, FrameDrum, Rim, Shaker, Heart, Gong, Cymbal, Swell, Guitar, Oud, Saz, Lute, Upright, Flageolet, JawHarp, Santur, Kalimba,
        Marimba, TongueDrum, SlitDrum, TubularBell, ElectricPiano, Fiddle, HurdyGurdy, BowedMetal, Glass, Organ, SqueezeBox, Ney, Duduk, Ocarina,
        WoodFlute, Recorder, Chalumeau, MuteBrass, LowBrass, HandDrum, BigFrame, FieldDrum, SeedRattle, RainStick, Anvil, Brushes,
    ];
}

/// Plays one note, mono at `RATE`. `vel` changes the tone as well as the level; `take` picks one of many slightly different performances.
pub fn play(inst: Inst, key: u8, held: f32, vel: f32, take: u64) -> Vec<f32> {
    let habits = inst.habits();
    let (players, apart) = habits.section;
    let secs = if habits.drum { habits.ring } else { held + habits.release };
    let mut out = vec![0.0; ((secs + apart) * RATE as f32) as usize + 1];
    for p in 0..players {
        let mut luck = Luck(take.wrapping_mul(7919) ^ (p << 32) ^ key as u64 ^ ((inst as u64) << 16));
        let late = if p == 0 { 0.0 } else { apart * luck.unit() };
        let note = Note { hz: hz(key as f32), secs, held, vel, luck, player: p, key };
        let sound = match note.perform(inst) {
            Sound::Graph(graph) => {
                let mut doc = SoundDoc::new("note", graph);
                (doc.duration, doc.sample_rate, doc.seed) = (secs, RATE, take ^ p);
                tono_core::render::render(&doc)
            }
            Sound::Wave(wave) => wave,
        };
        for (o, x) in out[(late * RATE as f32) as usize..].iter_mut().zip(sound) {
            *o += x / (players as f32).sqrt();
        }
    }
    out
}

pub fn hz(key: f32) -> f32 {
    440.0 * ((key - 69.0) / 12.0).exp2()
}

/// Small reproducible random numbers.
#[derive(Clone)]
pub struct Luck(pub u64);
impl Luck {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let z = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn either(&mut self) -> f32 {
        self.unit() * 2.0 - 1.0
    }
}

enum Sound {
    Graph(Node),
    Wave(Vec<f32>),
}

struct Note {
    hz: f32,
    secs: f32,
    held: f32,
    vel: f32,
    luck: Luck,
    player: u64,
    key: u8,
}

impl Note {
    fn perform(mut self, inst: Inst) -> Sound {
        let wave = match inst {
            Guitar => self.guitar(),
            Oud => self.oud(),
            Saz => self.saz(),
            Lute => self.lute(),
            Upright => self.upright(),
            Flageolet => self.flageolet(),
            JawHarp => self.jaw_harp(),
            Santur => self.santur(),
            Kalimba => self.kalimba(),
            Marimba => self.marimba(),
            TongueDrum => self.tongue_drum(),
            SlitDrum => self.slit_drum(),
            TubularBell => self.tubular(),
            ElectricPiano => self.electric_piano(),
            Fiddle => self.fiddle(),
            HurdyGurdy => self.hurdy_gurdy(),
            BowedMetal => self.bowed_metal(),
            Glass => self.glass(),
            Organ => self.organ(),
            SqueezeBox => self.squeeze_box(),
            Ney => self.ney(),
            Duduk => self.duduk(),
            Ocarina => self.ocarina(),
            WoodFlute => self.wood_flute(),
            Recorder => self.recorder(),
            Chalumeau => self.chalumeau(),
            MuteBrass => self.mute_brass(),
            LowBrass => self.low_brass(),
            HandDrum => self.hand_drum(),
            BigFrame => self.big_frame(),
            FieldDrum => self.field_drum(),
            SeedRattle => self.seed_rattle(),
            RainStick => self.rain_stick(),
            Anvil => self.anvil(),
            Brushes => self.brushes(),
            _ => return Sound::Graph(self.graph(inst)),
        };
        // Whatever still sounds at the end goes within a few milliseconds.
        let end = self.secs;
        Sound::Wave(tone::shape(wave, |t| 1.0 - tone::rise(t - end + 0.006, 0.006)))
    }

    fn graph(&mut self, inst: Inst) -> Node {
        match inst {
            Piano => self.piano(),
            Harp => self.harp(),
            Pizzicato => self.pizzicato(),
            Bass => self.bass(),
            Celesta => self.bars(&[(1.0, 1.0, 2.6), (2.0, 0.10, 1.2), (3.98, 0.16, 0.5), (9.1, 0.03, 0.12)]),
            Chime => self.bars(&[(1.0, 1.0, 3.0), (2.756, 0.30, 1.3), (5.404, 0.14, 0.5), (8.93, 0.05, 0.2)]),
            Bell => self.bars(&[(0.5, 0.25, 6.0), (1.0, 1.0, 5.5), (2.0, 0.22, 3.6), (2.71, 0.26, 3.0), (4.18, 0.10, 1.6), (5.33, 0.09, 1.0)]),
            Strings => self.strings(),
            Spiccato => self.spiccato(),
            Tremolo => self.tremolo(),
            Choir => self.choir(),
            Pad => self.pad(),
            Flute => self.flute(),
            Horn => self.horn(),
            Brass => self.brass(),
            Timpani => self.timpani(),
            Taiko => self.drum(64.0, 1.25, 0.55, 2_300.0),
            MidDrum => self.drum(122.0, 0.55, 0.5, 2_900.0),
            HighDrum => self.drum(335.0, 0.22, 0.45, 4_200.0),
            FrameDrum if self.key > 60 => self.drum(290.0, 0.16, 1.1, 3_600.0),
            FrameDrum => self.drum(96.0, 0.6, 0.35, 1_500.0),
            Rim => strike(vec![mode(790.0, 0.5, 0.10), mode(1_730.0, 0.30, 0.07), mode(2_950.0, 0.14, 0.04)]),
            Shaker => self.shaker(),
            Heart => self.heart(),
            Gong => self.metal(74.0, 1_700.0, 4.2, 0.3),
            Cymbal => self.metal(310.0, 9_500.0, 3.0, 1.0),
            Swell => self.swell(),
            _ => unreachable!("{inst:?} is not a graph"),
        }
    }

    fn catalogue(&self, voice: Voice, level: f32) -> Node {
        graph::chain([graph::catalogue(voice, &format!("midi:{}", self.key), self.secs, self.vel), graph::gain(level)])
    }

    /// Fades out at the written end, or earlier if the string has stopped by itself.
    fn damped(&self, body: Node, release: f32) -> Node {
        mul([body, env(0.0, 0.0, 1.0, release)])
    }

    /// Seconds between the written end and silence.
    fn stop(&self) -> f32 {
        (self.secs - self.held).max(0.05)
    }

    /// Bend into the note and vibrato; the rest is added where it is needed.
    fn expression(&mut self, from: f32, into: f32, rate: f32, width: f32, after: f32) -> Expression {
        // Nobody slides into every note, and a short one leaves no time for it.
        let from = from * (self.held / 0.4).clamp(0.35, 1.0) * (0.4 + 0.8 * self.luck.unit());
        let into = into.min(self.held * 0.5);
        let rate = rate * (1.0 + 0.07 * self.luck.either());
        let (width, after) = (width * (1.0 + 0.2 * self.luck.either()), after * (1.0 + 0.3 * self.luck.either()));
        Expression { from, into, rate, width, after, grow: 0.5, drift: 1.0, sigh: 0.0, held: self.held, release: self.stop(), seed: self.luck.next() }
    }
}
