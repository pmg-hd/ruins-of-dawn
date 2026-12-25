//! The orchestra: every instrument as a Tono synthesis graph, one note at a time.
use tono_core::{
    catalog::{self, Voice},
    dsl::{Adsr, Curve, Modulator, Node, NoiseColor, Shape, SoundDoc, Value},
    song::{Song, note_vel},
};

pub const RATE: u32 = 48_000;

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
}
use Inst::*;

pub const SWELL_SECS: f32 = 1.6;

impl Inst {
    pub const ALL: [Inst; 26] = [
        Piano, Harp, Pizzicato, Bass, Celesta, Chime, Bell, Strings, Spiccato, Tremolo, Choir, Pad, Flute,
        Horn, Brass, Timpani, Taiko, MidDrum, HighDrum, FrameDrum, Rim, Shaker, Heart, Gong, Cymbal, Swell,
    ];
    pub fn is_drum(self) -> bool {
        matches!(self, Taiko | MidDrum | HighDrum | FrameDrum | Rim | Shaker | Heart | Gong | Cymbal | Swell)
    }
    /// Plucked and struck instruments ring on by themselves: patterns hold them until the chord changes.
    pub fn rings(self) -> bool {
        matches!(self, Piano | Harp | Celesta | Chime | Bell)
    }
    /// How far coding noise has to stay under the instrument in every band, in dB. Bare strings and bells need the cleanest recordings; a
    /// section of players covers more.
    pub fn purity(self) -> f32 {
        match self {
            HighDrum | Shaker | Cymbal | Swell | Gong => 12.0,
            Taiko | MidDrum | FrameDrum | Rim | Heart => 18.0,
            Strings | Spiccato | Tremolo | Choir | Pad | Brass => 20.0,
            Horn | Flute | Pizzicato | Timpani | Bass => 23.0,
            Piano | Harp | Celesta | Chime | Bell => 25.0,
        }
    }
    /// How far from the grid the player may land, in seconds.
    pub fn looseness(self) -> f32 {
        match self {
            Piano | Harp | Celesta | Flute => 0.009,
            Strings | Choir | Pad | Bell => 0.012,
            Heart | Swell => 0.0,
            _ => 0.005,
        }
    }
    /// How early the player starts for the note to be heard on time.
    pub fn attack(self) -> f32 {
        match self {
            Strings | Choir | Pad => 0.040,
            Flute | Horn => 0.025,
            Brass | Tremolo => 0.018,
            Spiccato => 0.008,
            _ => 0.0,
        }
    }
    /// Share of the written length that is played.
    pub fn length(self) -> f32 {
        match self {
            Spiccato => 0.55,
            Horn | Brass => 0.94,
            Flute => 0.97,
            _ => 1.0,
        }
    }
    /// Typical notes, by which instruments are levelled.
    pub fn reference(self) -> &'static [u8] {
        match self {
            Bass | Timpani => &[33, 38, 43],
            Strings | Choir => &[50, 62, 74],
            Chime | Tremolo => &[81, 86],
            Celesta | Flute => &[74, 79, 84],
            Bell => &[60, 65],
            Horn | Pad | Harp | Pizzicato => &[52, 60, 67],
            Brass | Spiccato => &[48, 55, 62],
            Piano => &[50, 60, 72, 79],
            _ => &[60],
        }
    }
    /// Seconds a note goes on after its written end.
    pub fn release(self) -> f32 {
        match self {
            Piano => 0.45,
            Harp => 0.7,
            Pizzicato | Bass => 0.25,
            Celesta | Chime => 1.2,
            Bell => 2.4,
            Strings => 0.45,
            Spiccato => 0.12,
            Tremolo => 0.5,
            Choir => 0.8,
            Pad => 1.5,
            Flute => 0.16,
            Horn => 0.28,
            Brass => 0.22,
            Timpani => 0.8,
            _ => 0.0,
        }
    }
    /// Drums last as long as they ring, whatever the score says.
    fn ring(self) -> f32 {
        match self {
            Taiko => 1.3,
            MidDrum => 0.6,
            HighDrum => 0.3,
            FrameDrum => 0.7,
            Rim => 0.4,
            Shaker => 0.16,
            Heart => 0.9,
            Gong => 4.5,
            Cymbal => 3.2,
            Swell => SWELL_SECS + 0.25,
            _ => 0.0,
        }
    }
    /// Players of a section, who are never exactly together: how many, and how many seconds apart at most.
    fn section(self) -> (u64, f32) {
        match self {
            Strings => (5, 0.030),
            Spiccato => (4, 0.012),
            Tremolo => (4, 0.040),
            Pizzicato => (3, 0.010),
            Choir => (6, 0.050),
            Horn => (3, 0.014),
            Brass => (4, 0.010),
            _ => (1, 0.0),
        }
    }
}

/// Plays one note, mono at `RATE`. `vel` changes the tone as well as the level; `take` picks one of many slightly different performances.
pub fn play(inst: Inst, key: u8, held: f32, vel: f32, take: u64) -> Vec<f32> {
    let (players, apart) = inst.section();
    let secs = if inst.is_drum() { inst.ring() } else { held + inst.release() };
    let mut out = vec![0.0; ((secs + apart) * RATE as f32) as usize + 1];
    for p in 0..players {
        let mut luck = Luck(take.wrapping_mul(7919) ^ (p << 32) ^ key as u64 ^ ((inst as u64) << 16));
        let late = if p == 0 { 0.0 } else { apart * luck.unit() };
        let note = Note { hz: hz(key as f32), secs, held, vel, luck, player: p, key };
        let mut doc = SoundDoc::new("note", note.graph(inst));
        (doc.duration, doc.sample_rate, doc.seed) = (secs, RATE, take ^ p);
        for (o, x) in out[(late * RATE as f32) as usize..].iter_mut().zip(tono_core::render::render(&doc)) {
            *o += x / (players as f32).sqrt();
        }
    }
    out
}

pub fn hz(key: f32) -> f32 {
    440.0 * ((key - 69.0) / 12.0).exp2()
}
fn cents(c: f32) -> f32 {
    (c / 1200.0).exp2()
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

// ---------- Shorthand for graphs ----------

fn chain(stages: impl IntoIterator<Item = Node>) -> Node {
    Node::Chain { stages: stages.into_iter().collect() }
}
fn mix(inputs: impl IntoIterator<Item = Node>) -> Node {
    Node::Mix { inputs: inputs.into_iter().collect() }
}
fn mul(inputs: impl IntoIterator<Item = Node>) -> Node {
    Node::Mul { inputs: inputs.into_iter().collect() }
}
fn gain(amount: impl Into<Value>) -> Node {
    Node::Gain { amount: amount.into() }
}
fn env(a: f32, d: f32, s: f32, r: f32) -> Node {
    Node::Env { adsr: Adsr { a, d, s, r, punch: 0.0 } }
}
/// Falls to -60 dB in `secs`.
fn decay(secs: f32) -> Node {
    gain(Modulator::Slide { from: 1.0, to: 0.001, secs, curve: Curve::Exp })
}
fn low(cutoff: impl Into<Value>, q: f32) -> Node {
    Node::Lowpass { cutoff: cutoff.into(), q }
}
fn high(cutoff: f32, q: f32) -> Node {
    Node::Highpass { cutoff: cutoff.into(), q }
}
fn band(cutoff: f32, q: f32) -> Node {
    Node::Bandpass { cutoff: cutoff.into(), q }
}
fn peak(cutoff: f32, q: f32, gain_db: f32) -> Node {
    Node::Peak { cutoff: cutoff.into(), q, gain_db }
}
fn noise(color: NoiseColor) -> Node {
    Node::Noise { color }
}
fn mode(freq: f32, gain: f32, decay: f32) -> tono_core::dsl::Mode {
    tono_core::dsl::Mode { freq, decay, gain }
}
/// A struck or plucked body. Tono allows 64 modes per bank, so larger ones are split. The contact is as short as Tono allows (0.3 ms) and
/// its low-pass effect is undone, so that the levels of the modes alone decide the tone.
fn strike(mut modes: Vec<tono_core::dsl::Mode>) -> Node {
    for m in &mut modes {
        let x = m.freq * 0.0003;
        let pulse = (std::f32::consts::PI * x).sin() / (std::f32::consts::PI * x) / (1.0 - x * x);
        m.gain /= pulse.clamp(0.25, 1.0);
    }
    mix(modes.chunks(64).map(|m| chain([Node::Impact { hardness: 1.0, velocity: 1.0 }, Node::Modal { modes: m.to_vec(), mix: 1.0 }])))
}
/// A burst of noise around `hz`: fingers, breath, skin, wood.
fn puff(hz: f32, q: f32, secs: f32, level: f32) -> Node {
    chain([noise(NoiseColor::White), band(hz, q), decay(secs), gain(level)])
}

/// A voice of the Tono catalogue holding one note for `secs`.
fn catalogue(voice: Voice, pitch: &str, secs: f32, vel: f32) -> Node {
    const BPM: f32 = 60.0;
    let mut song = Song::new("note", BPM);
    song.steps_per_beat = 48;
    song.add_voice("voice", &voice);
    song.add_pattern("note", 1, vec![note_vel(0, (secs * 48.0) as u32, pitch, vel)]);
    song.arrange("voice", "note", 0);
    let doc = song.to_doc().expect("a catalogue voice plays one note");
    let Node::Tracks { mut tracks, .. } = doc.root else { unreachable!("songs compile to tracks") };
    tracks.remove(0).node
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
    fn graph(mut self, inst: Inst) -> Node {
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
        }
    }

    fn catalogue(&self, voice: Voice, level: f32) -> Node {
        chain([catalogue(voice, &format!("midi:{}", self.key), self.secs, self.vel), gain(level)])
    }

    /// Fades out at the written end, or earlier if the string has stopped by itself.
    fn damped(&self, body: Node, release: f32) -> Node {
        mul([body, env(0.0, 0.0, 1.0, release)])
    }

    // ---------- Struck and plucked ----------

    /// Grand piano, played softly: stretched partials, three strings per note and the two-stage decay of a real soundboard.
    fn piano(&mut self) -> Node {
        let (f0, v) = (self.hz, self.vel);
        let sustain = 13.0 * (110.0 / f0).powf(0.55);
        let stretch = 0.00025 * (f0 / 220.0).powf(0.9);
        let mut strings = vec![];
        for n in (1..=40).map(|n| n as f32) {
            let f = f0 * n * (1.0 + stretch * n * n).sqrt();
            if f > 10_000.0 {
                break;
            }
            let hammer = (n * std::f32::consts::PI / 7.6).sin().abs() + 0.06;
            let level = 0.34 * hammer / n.powf(0.85) * (-f / (1_700.0 + 3_600.0 * v)).exp();
            let t60 = (sustain / (1.0 + 0.16 * (n - 1.0) + (f / 3_800.0).powi(2))).max(0.12);
            strings.push(mode(f, level * 0.60, t60 * 0.34));
            strings.push(mode(f * cents(0.9), level * 0.25, t60));
            strings.push(mode(f * cents(-1.1), level * 0.19, t60 * 0.9));
        }
        let wood = vec![mode(98.0, 0.05, 0.12), mode(187.0, 0.05, 0.10), mode(412.0, 0.025, 0.06)];
        let felt = puff(2_100.0, 0.6, 0.04, 0.07 * v);
        self.damped(mix([strike(strings), strike(wood), felt]), 0.4)
    }

    /// Nylon harp plucked near a third of the string.
    fn harp(&mut self) -> Node {
        let (f0, v) = (self.hz, self.vel);
        let sustain = 4.8 * (220.0 / f0).powf(0.42);
        let string = |n: f32| {
            let f = f0 * n * (1.0 + 0.00006 * n * n).sqrt();
            let pluck = (n * std::f32::consts::PI * 0.36).sin().abs() + 0.05;
            let level = 0.30 * pluck / n.powf(1.05) * (-f / (4_200.0 + 3_600.0 * v)).exp();
            mode(f, level, sustain / (1.0 + 0.35 * (n - 1.0) + (f / 5_000.0).powi(2)))
        };
        let strings = (1..=36).map(|n| string(n as f32)).filter(|m| m.freq < 11_000.0).collect();
        let board = vec![mode(118.0, 0.035, 0.22), mode(236.0, 0.04, 0.16), mode(415.0, 0.03, 0.10)];
        self.damped(mix([strike(strings), strike(board), puff(2_600.0, 0.8, 0.02, 0.05 * v)]), 0.6)
    }

    fn pizzicato(&mut self) -> Node {
        let f0 = self.hz * cents(5.0 * self.luck.either());
        let sustain = 0.62 * (220.0 / f0).powf(0.35);
        let string = |n: f32| {
            let f = f0 * n;
            let body = 1.0 + 0.9 * (-((f - 290.0) / 130.0).powi(2)).exp() + 0.6 * (-((f - 520.0) / 160.0).powi(2)).exp();
            let pluck = (n * std::f32::consts::PI * 0.22).sin().abs() + 0.04;
            mode(f, 0.34 * body * pluck / n.powf(1.2) * (-f / 2_100.0).exp(), sustain / (1.0 + 0.3 * (n - 1.0)))
        };
        let strings = (1..=20).map(|n| string(n as f32)).filter(|m| m.freq < 7_000.0).collect();
        self.damped(mix([strike(strings), puff(900.0, 0.8, 0.03, 0.07 * self.vel)]), 0.12)
    }

    /// Plucked double bass over a soft sine, so that the root also reads on small speakers.
    fn bass(&mut self) -> Node {
        let f0 = self.hz;
        let string = |n: f32| {
            let f = f0 * n * (1.0 + 0.00012 * n * n).sqrt();
            let pluck = (n * std::f32::consts::PI * 0.27).sin().abs() + 0.05;
            let body = 1.0 + 0.8 * (-((f - 190.0) / 120.0).powi(2)).exp();
            mode(f, 0.4 * pluck * body / n.powf(0.85) * (-f / 2_100.0).exp(), 3.4 / (1.0 + 0.45 * (n - 1.0)))
        };
        let strings = (1..=24).map(|n| string(n as f32)).collect();
        self.damped(mix([strike(strings), self.catalogue(catalog::Bass::finger(), 0.16), puff(700.0, 0.9, 0.03, 0.06 * self.vel)]), 0.2)
    }

    /// Metal bars and bowls: `(ratio, level, seconds)` per partial, each split in two that beat slowly against each other.
    fn bars(&mut self, partials: &[(f32, f32, f32)]) -> Node {
        let register = (520.0 / self.hz).powf(0.35);
        let mut modes = vec![];
        for (i, &(ratio, level, secs)) in partials.iter().enumerate() {
            let f = self.hz * ratio;
            let level = 0.34 * level * if i == 0 { 1.0 } else { 0.35 + 0.8 * self.vel };
            modes.push(mode(f, level * 0.62, secs * register));
            modes.push(mode(f + 0.35 + 0.25 * i as f32, level * 0.38, secs * register));
        }
        modes.retain(|m| m.freq < 16_000.0);
        let mallet = puff((self.hz * 3.0).min(5_000.0), 1.0, 0.015, 0.03 * self.vel);
        self.damped(mix([strike(modes), mallet]), self.secs.min(0.9))
    }

    fn timpani(&mut self) -> Node {
        let f = self.hz;
        let modes = [(1.0, 1.0, 1.7), (1.5, 0.75, 1.4), (1.98, 0.55, 1.1), (2.44, 0.38, 0.8), (2.89, 0.26, 0.6), (3.4, 0.2, 0.45), (4.1, 0.14, 0.3)];
        let skin = modes.map(|(r, g, t)| mode(f * r, 0.36 * g * if r > 1.0 { 0.5 + 0.7 * self.vel } else { 1.0 }, t)).to_vec();
        self.damped(mix([strike(skin), puff(420.0, 0.6, 0.09, 0.45 * self.vel)]), 0.7)
    }

    /// A skin drum: membrane modes, a short pitch drop, and the slap that carries it on small speakers.
    fn drum(&mut self, f0: f32, ring: f32, slap: f32, stick: f32) -> Node {
        let v = self.vel;
        let f0 = f0 * cents(22.0 * self.luck.either());
        const SKIN: [(f32, f32, f32); 9] = [
            (1.0, 0.8, 1.0),
            (1.593, 0.42, 0.60),
            (2.136, 0.30, 0.45),
            (2.296, 0.24, 0.42),
            (2.653, 0.18, 0.32),
            (2.918, 0.15, 0.28),
            (3.50, 0.12, 0.20),
            (4.06, 0.10, 0.16),
            (4.90, 0.08, 0.12),
        ];
        let skin = SKIN.map(|(r, g, t)| mode(f0 * r * cents(9.0 * self.luck.either()), 0.42 * g * if r > 1.0 { 0.8 + 1.2 * v } else { 1.0 }, ring * t));
        let drop = Modulator::Slide { from: f0 * 1.55, to: f0, secs: 0.07, curve: Curve::Exp };
        let thump = chain([Node::Sine { freq: drop.into() }, decay(ring * 0.55), gain(0.42 + 0.12 * v)]);
        let hand = puff(f0.max(110.0) * 5.0, 0.5, 0.12, slap * (0.8 + 1.7 * v));
        let click = strike(vec![mode(stick, slap * 0.30 * v, 0.022), mode(stick * 0.61, slap * 0.40 * v, 0.035), mode(stick * 0.33, slap * 0.35 * v, 0.05)]);
        // A little saturation gives low drums overtones that a phone can play.
        let head = chain([mix([strike(skin.to_vec()), thump]), Node::Drive { amount: 1.7.into(), shape: Default::default(), aa: None }]);
        chain([mix([head, hand, click]), low(1_800.0 + 7_500.0 * v, 0.6), gain(0.55)])
    }

    /// Seeds thrown forward and back.
    fn shaker(&mut self) -> Node {
        let grain = mul([noise(NoiseColor::White), env(0.014, 0.07, 0.0, 0.0), env(0.014, 0.07, 0.0, 0.0)]);
        chain([grain, high(4_200.0, 0.8), peak(7_400.0 + 600.0 * self.luck.either(), 1.2, 6.0), low(13_000.0, 0.6), gain(0.5)])
    }

    /// A muffled heartbeat, with enough body above 100 Hz to be heard on a phone.
    fn heart(&mut self) -> Node {
        let drop = Modulator::Slide { from: 96.0, to: 52.0, secs: 0.06, curve: Curve::Exp };
        let tone = chain([Node::Sine { freq: drop.into() }, decay(0.42), gain(0.6)]);
        let chest = chain([noise(NoiseColor::Brown), band(135.0, 0.9), decay(0.12), gain(0.8)]);
        let knock = strike(vec![mode(176.0, 0.10, 0.12), mode(262.0, 0.06, 0.09), mode(391.0, 0.035, 0.06)]);
        chain([mix([tone, chest, knock]), gain(0.8)])
    }

    /// A plate with 64 unrelated modes between two frequencies.
    fn metal(&mut self, from: f32, to: f32, ring: f32, wash: f32) -> Node {
        let span = to / from;
        let mut modes = vec![];
        for i in 0..64 {
            let x = (i as f32 + self.luck.unit()) / 64.0;
            modes.push(mode(from * span.powf(x), 0.05 * (0.4 + 0.6 * self.luck.unit()) * (1.0 - 0.5 * x), ring * (1.1 - 0.75 * x)));
        }
        let hit = chain([noise(NoiseColor::White), decay(0.05), gain(0.9)]);
        let plate = chain([hit, Node::Modal { modes, mix: 1.0 }]);
        let air = chain([noise(NoiseColor::White), high(3_800.0, 0.7), low(11_500.0, 0.6), decay(ring * 0.8), gain(0.07 * wash)]);
        chain([mix([plate, air]), low(1_500.0 + 10_000.0 * self.vel, 0.6), gain(0.5)])
    }

    fn swell(&mut self) -> Node {
        let grow = || env(SWELL_SECS, 0.0, 1.0, 0.25);
        let bright = Modulator::Slide { from: 1_800.0, to: 11_000.0, secs: SWELL_SECS, curve: Curve::Exp };
        let wash = chain([noise(NoiseColor::White), high(2_400.0, 0.7), peak(5_200.0, 0.8, 3.0), low(bright, 0.6), gain(0.3)]);
        mul([wash, grow(), grow(), grow()])
    }

    // ---------- Bowed, blown and sung ----------

    /// One player's intonation: vibrato for most, a slow wander for the others.
    fn intonation(&mut self, width: f32, spread: f32) -> Value {
        let f = self.hz * cents(if self.player == 0 { 0.0 } else { spread * self.luck.either() });
        if self.player % 3 == 2 {
            let (from, to) = (f * cents(-width * 0.6), f * cents(width * 0.6));
            return Modulator::Rand { from, to, rate: 3.0 + 2.0 * self.luck.unit(), seed: self.luck.next() >> 40 }.into();
        }
        let rate = 4.8 + 1.3 * self.luck.unit();
        Modulator::Lfo { shape: Shape::Sine, rate, depth: f * (cents(width * (0.7 + 0.5 * self.luck.unit())) - 1.0), center: f }.into()
    }

    /// Resonances of the wooden box: violins above, cellos and basses below middle C.
    fn box_of_wood(&self) -> [Node; 4] {
        let s = if self.key >= 58 { 1.0 } else { 0.5 };
        [high((self.hz * 0.7).min(170.0), 0.7), peak(285.0 * s, 1.3, 2.5), peak(490.0 * s, 1.6, 2.0), peak(2_300.0 * s.sqrt(), 0.9, 2.0)]
    }

    fn strings(&mut self) -> Node {
        let v = self.vel;
        let bow = if self.player == 0 { self.catalogue(catalog::Strings::warm(), 1.0) } else { Node::Sawtooth { freq: self.intonation(11.0, 7.0) } };
        let edge = 1_300.0 + 4_300.0 * v + 0.9 * self.hz;
        let attack = (0.20 - 0.10 * v).min(self.held * 0.45).max(0.03);
        let opening = Adsr { a: attack * 2.2, d: 0.8, s: 0.8, r: 0.4, punch: 0.0 };
        let [a, b, c, d] = self.box_of_wood();
        let tone = chain([bow, a, b, c, d, low(Modulator::EnvMod { adsr: opening, from: edge * 0.45, to: edge }, 0.55), gain(0.26)]);
        let hair = chain([noise(NoiseColor::Pink), band(2_600.0, 0.6), gain(0.014 + 0.016 * v)]);
        // Long notes grow towards their middle, as a phrase would.
        let swell = Adsr { a: self.held * 0.45, d: self.held * 0.5, s: 0.4, r: 0.1, punch: 0.0 };
        let from = if self.held > 0.9 { 0.72 } else { 0.95 };
        mul([chain([mix([tone, hair]), gain(Modulator::EnvMod { adsr: swell, from, to: 1.0 })]), env(attack, 0.0, 1.0, 0.45), env(attack * 0.5, 0.0, 1.0, 0.6)])
    }

    fn spiccato(&mut self) -> Node {
        let v = self.vel;
        let bow = Node::Sawtooth { freq: (self.hz * cents(7.0 * self.luck.either())).into() };
        let [a, b, c, d] = self.box_of_wood();
        let bite = Modulator::Slide { from: 1_500.0 + 4_800.0 * v, to: 700.0 + 1_400.0 * v, secs: 0.12, curve: Curve::Exp };
        let tone = chain([bow, a, b, c, d, low(bite, 0.7), gain(0.42)]);
        let hair = puff(2_900.0, 0.8, 0.05, 0.12 * v);
        mul([mix([tone, hair]), env(0.007, 0.16, 0.16, 0.11), env(0.004, 0.0, 1.0, 0.11)])
    }

    fn tremolo(&mut self) -> Node {
        let bow = Node::Sawtooth { freq: self.intonation(9.0, 9.0) };
        let shake = Node::Tremolo { rate: 10.5 + 2.6 * self.luck.unit(), depth: 0.72 };
        let hair = chain([noise(NoiseColor::Pink), band(3_400.0, 0.7), gain(0.05)]);
        let edge = 1_600.0 + 2_600.0 * self.vel + 0.8 * self.hz;
        let tone = chain([mix([chain([bow, gain(0.24)]), hair]), high(self.hz * 0.8, 0.7), peak(2_300.0, 0.9, 2.0), low(edge, 0.6), shake]);
        let a = (self.held * 0.4).min(0.9);
        mul([tone, env(a, 0.0, 1.0, 0.5), env(a * 0.5, 0.0, 1.0, 0.5)])
    }

    /// Women above middle C, men below. Dark vowel when soft, open when loud.
    fn choir(&mut self) -> Node {
        let v = self.vel;
        let open = ((v - 0.3) * 2.0).clamp(0.0, 1.0);
        let vowel = |oo: f32, ah: f32| oo + (ah - oo) * open;
        let s = if self.key >= 57 { 1.0 } else { 0.84 };
        let f1 = (vowel(400.0, 790.0) * s).max(self.hz * 1.04);
        let throat = [
            Node::Highshelf { cutoff: 700.0.into(), gain_db: -9.0 },
            peak(f1, 2.6, 11.0),
            peak((vowel(860.0, 1_220.0) * s).max(f1 * 1.35), 4.0, 10.0),
            peak(2_850.0 * s, 5.0, 11.0),
            peak(3_700.0 * s, 5.0, 7.0),
            low(5_600.0, 0.6),
        ];
        let folds = Node::Sawtooth { freq: self.intonation(17.0, 9.0) };
        let breath = chain([noise(NoiseColor::Pink), gain(0.11)]);
        let voice = chain([mix([folds, breath])].into_iter().chain(throat).chain([gain(0.085)]));
        let a = (self.held * 0.35).min(0.42);
        mul([voice, env(a, 0.0, 1.0, 0.8), env(a * 0.6, 0.0, 1.0, 0.8)])
    }

    /// Warm bed: slowly drifting saws far below their edge, over a sine.
    fn pad(&mut self) -> Node {
        let f = self.hz;
        let saws = |f: f32, detune_cents| Node::Super { wave: Default::default(), freq: f.into(), voices: 5, detune_cents };
        let cutoff = Modulator::Rand { from: 420.0 + 0.5 * f, to: 850.0 + 0.9 * f, rate: 0.7, seed: self.key as u64 };
        let body = chain([mix([chain([saws(f, 9.0), gain(0.5)]), chain([saws(f * 2.0, 6.0), gain(0.10)])]), low(cutoff, 0.6), low(2_600.0, 0.6)]);
        let round = chain([Node::Sine { freq: f.into() }, gain(0.12)]);
        let a = (self.held * 0.4).min(1.1);
        mul([mix([body, round]), env(a, 0.0, 1.0, 1.5), env(a * 0.5, 0.0, 1.0, 1.5)])
    }

    /// Concert flute. The vibrato grows in after the attack; it is phase modulation below the audio range.
    fn flute(&mut self) -> Node {
        let (f, v) = (self.hz, self.vel);
        let rate = 5.0 + 0.3 * self.luck.unit();
        let depth = if self.held > 0.35 { f * (cents(15.0) - 1.0) / rate } else { 0.0 };
        let height = ((self.key as f32 - 62.0) / 30.0).clamp(0.0, 1.0);
        let partial = |n: f32, level: f32| {
            let scoop = Modulator::Slide { from: f * n * cents(-14.0), to: f * n, secs: 0.07, curve: Curve::Lin };
            let index = Modulator::Slide { from: 0.0, to: depth * n, secs: 0.55, curve: Curve::Exp };
            let shimmer = Node::Tremolo { rate, depth: if n > 1.0 { 0.3 } else { 0.1 } };
            chain([Node::Fm { freq: scoop.into(), ratio: rate / (f * n), index: index.into() }, shimmer, gain(level)])
        };
        let bright = 0.5 + 0.7 * v;
        let tone = mix([
            partial(1.0, 0.36),
            partial(2.0, 0.36 * bright * (0.40 - 0.24 * height)),
            partial(3.0, 0.36 * bright * (0.20 - 0.15 * height)),
            partial(4.0, 0.36 * bright * (0.07 - 0.05 * height)),
            partial(5.0, 0.36 * bright * (0.03 - 0.02 * height)),
        ]);
        let air = mix([
            chain([noise(NoiseColor::White), band((f * 2.0).min(3_800.0), 0.5), gain(0.02 + 0.03 * v)]),
            self.catalogue(catalog::Flute::concert(), 0.06),
        ]);
        let chiff = puff((f * 2.1).min(4_500.0), 1.6, 0.10, 0.05 * v);
        let a = 0.045 + 0.03 * (1.0 - v);
        mul([mix([tone, air, chiff]), env(a, 0.25, 0.86, 0.15), env(a * 0.5, 0.0, 1.0, 0.16)])
    }

    fn horn(&mut self) -> Node {
        let v = self.vel;
        let edge = 420.0 + 0.9 * self.hz + 2_500.0 * v * v;
        let lip = Adsr { a: 0.09, d: 0.35, s: 0.62, r: 0.25, punch: 0.0 };
        let cutoff = || Modulator::EnvMod { adsr: lip, from: edge * 0.4, to: edge };
        let buzz = Node::Sawtooth { freq: self.intonation(4.0, 5.0) };
        let bell = [high(80.0, 0.7), low(cutoff(), 0.6), low(cutoff(), 0.5), peak(430.0, 1.1, 3.5), peak(1_250.0, 1.4, 2.0), gain(0.34)];
        mul([chain([buzz].into_iter().chain(bell)), env(0.055, 0.3, 0.85, 0.28), env(0.03, 0.0, 1.0, 0.28)])
    }

    fn brass(&mut self) -> Node {
        let v = self.vel;
        let edge = 700.0 + 0.9 * self.hz + 4_300.0 * v * v;
        let lip = Adsr { a: 0.05, d: 0.25, s: 0.66, r: 0.2, punch: 0.0 };
        let cutoff = Modulator::EnvMod { adsr: lip, from: edge * 0.35, to: edge };
        let buzz = if self.player == 0 { self.catalogue(catalog::Brass::section(), 1.4) } else { Node::Sawtooth { freq: self.intonation(5.0, 6.0) } };
        let bell = [high(100.0, 0.7), low(cutoff, 0.8), peak(620.0, 0.9, 2.5), peak(1_500.0, 1.0, 3.0), low(5_200.0, 0.6), gain(0.26)];
        mul([chain([buzz].into_iter().chain(bell)), env(0.022, 0.2, 0.8, 0.2), env(0.012, 0.0, 1.0, 0.22)])
    }
}

