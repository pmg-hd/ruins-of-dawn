//! A small music notation, and the accompaniment patterns that turn chord symbols into parts.
//!
//! - Chords: `"Gmaj7 | A7sus4 A7 | %"`: bars split by `|`, chords share the bar evenly, `%` repeats the previous bar.
//! - Melody: `"D5:1.5 E5:.5 F#5:2 | r:1 ..."`: pitch and beats; a missing length repeats the last one, `r` is a rest.
//! - Patterns: one token per step. Numbers climb the notes of the chord from the bass, `.` rests, `!` accents, `_` holds.
//! - Drums: `X` accent, `x` normal, `o` soft, `T` and `t` on the rim, `.` rest; spaces are ignored.
//! - Degrees: `"1:1.5 2:.5 3:2 | 5 ..."`, see `Scale`: the same melody in any key and mode.
//!
//! A beat is whatever the metre counts: a 7/8 bar has seven of them, and its tempo counts eighths.
//!
//! Mistakes in the notation panic: the pieces are constant data and only the composing tools read them.
use super::band::{Inst, SWELL_SECS};
use crate::{
    music::bank::{Axis, Fade, Home, Rate},
    types::Music,
};

#[derive(Clone, Copy, Debug)]
pub struct Note {
    /// Beats from the start of the piece, or of the loop for a free layer.
    pub at: f32,
    pub len: f32,
    pub key: u8,
    pub vel: f32,
    pub inst: Inst,
}

#[derive(Clone, Debug)]
pub struct Chord {
    pub at: f32,
    pub len: f32,
    /// Pitch classes from the root up.
    pub tones: Vec<u8>,
    pub bass: u8,
}
impl Chord {
    pub fn contains(&self, key: u8) -> bool {
        self.tones.contains(&(key % 12)) || key % 12 == self.bass
    }
    /// Bass note in the octave above `lowest`, then every chord tone upwards.
    fn ladder(&self, lowest: u8, step: usize) -> u8 {
        let bass = lowest + (self.bass + 12 - lowest % 12) % 12;
        if step == 0 { bass } else { (bass + 1..=127).filter(|&k| self.contains(k)).nth(step - 1).unwrap_or(127) }
    }
}

/// Instruments that enter and leave together, and how they are recorded and mixed.
#[derive(Clone, Debug)]
pub struct Layer {
    pub name: &'static str,
    pub db: f32,
    pub pan: f32,
    pub hall: f32,
    pub wide: f32,
    pub rate: Rate,
    /// Bars per recorded cell. Equal cells are recorded once.
    pub cell: u32,
    pub fades: Vec<Fade>,
    pub pass: Option<(u32, u32)>,
    /// Length in bars of a layer that loops on its own over a pedal, whatever the piece does; 0 follows the piece.
    pub cycle: u32,
    pub notes: Vec<Note>,
    /// Chords the layer was written for.
    pub chords: Vec<Chord>,
    /// Dynamics over the piece: `(from beat, to beat, gain, gain)`.
    pub hairpins: Vec<(f32, f32, f32, f32)>,
    /// The melody has to agree with the harmony on strong beats.
    pub melody: bool,
    /// Stays, softly, while the piece rests.
    pub rest: bool,
    /// Plays the notes of another layer, under other conditions.
    pub twin: Option<usize>,
}
impl Layer {
    pub fn new(name: &'static str, db: f32) -> Self {
        Self {
            name,
            db,
            pan: 0.0,
            hall: 0.3,
            wide: 0.0,
            rate: Rate::Mid,
            cell: 1,
            fades: vec![],
            pass: None,
            cycle: 0,
            notes: vec![],
            chords: vec![],
            hairpins: vec![],
            melody: false,
            rest: false,
            twin: None,
        }
    }
    pub fn pan(self, pan: f32) -> Self {
        Self { pan, ..self }
    }
    pub fn hall(self, hall: f32) -> Self {
        Self { hall, ..self }
    }
    pub fn wide(self, wide: f32) -> Self {
        Self { wide, ..self }
    }
    pub fn rate(self, rate: Rate) -> Self {
        Self { rate, ..self }
    }
    pub fn cell(self, cell: u32) -> Self {
        Self { cell, ..self }
    }
    /// Silent while `axis` is at `from`, full at `to`. Several fades multiply.
    pub fn fade(mut self, axis: Axis, from: f32, to: f32) -> Self {
        self.fades.push(Fade(axis, from, to));
        self
    }
    /// Plays only in pass `n` out of every `of`.
    pub fn pass(self, n: u32, of: u32) -> Self {
        Self { pass: Some((n, of)), ..self }
    }
    pub fn melody(self) -> Self {
        Self { melody: true, ..self }
    }
    pub fn rest(self) -> Self {
        Self { rest: true, ..self }
    }
}

#[derive(Clone, Debug)]
pub struct Piece {
    pub music: Music,
    pub home: Home,
    pub bpm: f32,
    pub meter: u32,
    pub bars: u32,
    /// `(name, first bar, bars)`.
    pub sections: Vec<(&'static str, u32, u32)>,
    pub chords: Vec<Chord>,
    pub layers: Vec<Layer>,
    /// Trim of the whole piece.
    pub db: f32,
    /// Bars where it may begin, taken in turns.
    pub entries: Vec<u32>,
    /// Bars where it may come back after a rest. Left empty, it is every section that no layer joins in the middle of a cell.
    pub returns: Vec<u32>,
    /// What repeats, one for each phase.
    pub loops: Vec<(u32, u32)>,
    /// Beats by which the second half of every beat comes late; 1/6 is a triplet.
    pub swing: f32,
    // Where the next part is written.
    layer: usize,
    start: f32,
    beats: f32,
    harmony: Vec<Chord>,
    cycle: u32,
    octave: i32,
}

impl Piece {
    /// `key` is the tonic, with an `m` behind it for minor: `"G"`, `"F#m"`.
    pub fn new(music: Music, bpm: f32, meter: u32, key: &str) -> Self {
        Self {
            music,
            home: parse_home(key),
            bpm,
            meter,
            bars: 0,
            sections: vec![],
            chords: vec![],
            layers: vec![],
            db: 0.0,
            entries: vec![0],
            returns: vec![],
            loops: vec![],
            swing: 0.0,
            layer: 0,
            start: 0.0,
            beats: 0.0,
            harmony: vec![],
            cycle: 0,
            octave: 0,
        }
    }

    pub fn beat_secs(&self) -> f32 {
        60.0 / self.bpm
    }

    pub fn layer(&mut self, layer: Layer) -> usize {
        self.layers.push(layer);
        self.layers.len() - 1
    }
    /// Another way to bring in the same music, for layers that answer to one axis or another.
    pub fn also(&mut self, layer: usize, change: impl Fn(Layer) -> Layer) {
        let twin = Layer { fades: vec![], pass: None, twin: Some(layer), ..self.layers[layer].clone() };
        self.layers.push(change(twin));
    }
    /// Moves everything that has a pitch.
    pub fn transpose(&mut self, semitones: i32) {
        let turn = |pc: u8| (pc as i32 + semitones).rem_euclid(12) as u8;
        for n in self.layers.iter_mut().flat_map(|l| &mut l.notes).filter(|n| !n.inst.is_drum()) {
            n.key = (n.key as i32 + semitones) as u8;
        }
        for c in &mut self.chords {
            c.bass = turn(c.bass);
            c.tones.iter_mut().for_each(|t| *t = turn(*t));
        }
        self.home.tonic = turn(self.home.tonic);
    }
    /// Sorts the notes and hands them to the twins; call once, at the end.
    pub fn finish(mut self) -> Self {
        if self.loops.is_empty() {
            self.loops.push((0, self.bars));
        }
        for i in 0..self.layers.len() {
            if let Some(twin) = self.layers[i].twin {
                let Layer { notes, chords, hairpins, cycle, .. } = self.layers[twin].clone();
                self.layers[i] = Layer { notes, chords, hairpins, cycle, ..self.layers[i].clone() };
            }
            self.layers[i].notes.sort_by(|a, b| a.at.total_cmp(&b.at).then(a.key.cmp(&b.key)));
        }
        if let ([(from, to)], true) = (&self.loops[..], self.returns.is_empty()) {
            let starts = self.sections.iter().map(|s| s.1).filter(|b| (from..to).contains(&b) && self.aligned(*b));
            self.returns = starts.collect();
        }
        self
    }

    /// Every layer that follows the piece begins a cell in this bar.
    pub fn aligned(&self, bar: u32) -> bool {
        self.layers.iter().all(|l| l.cycle > 0 || bar.is_multiple_of(l.cell))
    }

    /// Appends a section with these chords; the parts that follow are written into it.
    pub fn section(&mut self, name: &'static str, chords: &str) -> &mut Self {
        self.start = (self.bars * self.meter) as f32;
        self.harmony = parse_chords(chords, self.start, self.meter);
        let bars = chords.split('|').count() as u32;
        self.sections.push((name, self.bars, bars));
        self.chords.extend(self.harmony.iter().cloned());
        self.bars += bars;
        self.beats = (bars * self.meter) as f32;
        self.cycle = 0;
        self
    }

    /// The parts that follow loop on their own over these chords.
    pub fn free(&mut self, chords: &str) -> &mut Self {
        self.start = 0.0;
        self.harmony = parse_chords(chords, 0.0, self.meter);
        self.cycle = chords.split('|').count() as u32;
        self.beats = (self.cycle * self.meter) as f32;
        self
    }

    /// Picks the layer to write on.
    pub fn on(&mut self, layer: usize) -> &mut Self {
        self.layer = layer;
        self.octave = 0;
        let l = &mut self.layers[layer];
        l.cycle = self.cycle;
        if self.cycle > 0 {
            l.chords = self.harmony.clone();
        }
        self
    }

    /// Dynamics of the layer over this section.
    pub fn hairpin(&mut self, from: f32, to: f32) -> &mut Self {
        let span = (self.start, self.start + self.beats, from, to);
        self.layers[self.layer].hairpins.push(span);
        self
    }

    /// Transposes the melodies that follow by whole octaves.
    pub fn octave(&mut self, n: i32) -> &mut Self {
        self.octave = n;
        self
    }

    /// A written line, starting `bar` bars into the section. `+` joins the notes of a chord; a long note may fill several bars.
    pub fn line(&mut self, inst: Inst, vel: f32, bar: u32, melody: &str) -> &mut Self {
        let meter = self.meter as f32;
        let (mut at, mut len) = (bar as f32 * meter, 1.0);
        for tokens in melody.split('|') {
            for token in tokens.split_whitespace() {
                let (name, beats) = token.split_once(':').unwrap_or((token, ""));
                if !beats.is_empty() {
                    len = beats.parse().unwrap_or_else(|_| panic!("bad length: {token}"));
                }
                if name != "r" {
                    // The first beat of the bar leads, off-beats step back.
                    let beat = at % meter;
                    let accent = if beat < 0.01 { 1.06 } else if beat % 1.0 < 0.01 { 1.0 } else { 0.92 };
                    for name in name.split('+') {
                        self.push(inst, (parse_key(name) as i32 + 12 * self.octave) as u8, at, len, vel * accent);
                    }
                }
                at += len;
            }
            let late = (at / meter - (at / meter).round()).abs();
            assert!(late < 0.01, "{:?} {}: this bar is {at} beats in: {tokens}", self.music, self.layers[self.layer].name);
            at = (at / meter).round() * meter;
        }
        assert!(at <= self.beats + 0.01, "{:?} {}: the line is longer than its section", self.music, self.layers[self.layer].name);
        self
    }

    /// Sustained chords, `voices` notes from `lowest` up. A chord always gets the same voicing; rich ones leave the root and the fifth to
    /// the bass.
    pub fn pad(&mut self, inst: Inst, vel: f32, voices: usize, lowest: &str) -> &mut Self {
        let lowest = parse_key(lowest);
        for c in self.harmony.clone() {
            let mut tones = c.tones.clone();
            for spare in [0, 7] {
                if tones.len() > voices.max(3) {
                    tones.retain(|&t| t != (c.tones[0] + spare) % 12);
                }
            }
            for key in (lowest..=127).filter(|&k| tones.contains(&(k % 12))).take(voices) {
                self.push(inst, key, c.at - self.start, c.len, vel);
            }
        }
        self
    }

    /// Repeats a pattern of chord-ladder steps, `step` beats each. Ringing instruments last until the chord changes.
    pub fn arp(&mut self, inst: Inst, vel: f32, lowest: &str, step: f32, pattern: &str) -> &mut Self {
        let lowest = parse_key(lowest);
        let tokens: Vec<&str> = pattern.split_whitespace().filter(|t| *t != "|").collect();
        let chords = self.harmony.clone();
        for i in 0..(self.beats / step + 0.01) as usize {
            let token = tokens[i % tokens.len()];
            if token == "." || token == "_" {
                continue;
            }
            let at = i as f32 * step;
            let Some(c) = chords.iter().rev().find(|c| c.at <= self.start + at + 0.01) else { continue };
            let held = 1 + (1..tokens.len()).take_while(|k| tokens[(i + k) % tokens.len()] == "_").count();
            let accent = token.ends_with('!');
            let rung = token.trim_end_matches('!').parse().unwrap_or_else(|_| panic!("bad step: {token}"));
            let bar_left = self.meter as f32 - at % self.meter as f32;
            let len = if inst.rings() { (c.at + c.len - self.start - at).min(bar_left + 0.5) } else { held as f32 * step };
            let weight = if accent { 1.25 } else if at % 1.0 == 0.0 { 1.0 } else { 0.86 };
            self.push(inst, c.ladder(lowest, rung), at, len, vel * weight);
        }
        self
    }

    /// Repeats a drum pattern, `step` beats per character.
    pub fn drum(&mut self, inst: Inst, vel: f32, step: f32, pattern: &str) -> &mut Self {
        let hits: Vec<char> = pattern.chars().filter(|c| !c.is_whitespace() && *c != '|').collect();
        for i in 0..(self.beats / step + 0.01) as usize {
            let (weight, key) = match hits[i % hits.len()] {
                'X' => (1.0, 60),
                'x' => (0.74, 60),
                'o' => (0.48, 60),
                'T' => (0.85, 61),
                't' => (0.55, 61),
                _ => continue,
            };
            self.push(inst, key, i as f32 * step, step, vel * weight);
        }
        self
    }

    /// One hit, `beat` beats into the section (negative counts from its end).
    pub fn hit(&mut self, inst: Inst, vel: f32, beat: f32) -> &mut Self {
        let at = if beat < 0.0 { self.beats + beat } else { beat };
        self.push(inst, 60, at, 4.0, vel);
        self
    }

    /// Rolled cymbal that peaks at the end of the section.
    pub fn swell_out(&mut self, vel: f32) -> &mut Self {
        let beats = SWELL_SECS / self.beat_secs();
        self.hit(Inst::Swell, vel, -beats)
    }

    pub fn beats_total(&self) -> f32 {
        (self.bars * self.meter) as f32
    }

    fn push(&mut self, inst: Inst, key: u8, at: f32, len: f32, vel: f32) {
        let at = if (at.fract() - 0.5).abs() < 0.01 { at + self.swing } else { at };
        self.layers[self.layer].notes.push(Note { at: self.start + at, len, key, vel: vel.min(1.0), inst });
    }
}

fn parse_chords(chords: &str, start: f32, meter: u32) -> Vec<Chord> {
    let mut out = vec![];
    let mut previous = String::new();
    for (bar, symbols) in chords.split('|').map(str::trim).enumerate() {
        let symbols = if symbols == "%" { previous.clone() } else { symbols.to_string() };
        let names: Vec<&str> = symbols.split_whitespace().collect();
        let len = meter as f32 / names.len() as f32;
        for (i, name) in names.iter().enumerate() {
            let (tones, bass) = parse_chord(name);
            out.push(Chord { at: start + (bar as u32 * meter) as f32 + i as f32 * len, len, tones, bass });
        }
        previous = symbols;
    }
    out
}

fn pitch_class(letter: char) -> u8 {
    match letter {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => panic!("bad note letter: {letter}"),
    }
}

/// Splits a leading note name such as `Bb` or `F#` from the rest.
fn split_root(s: &str) -> (u8, &str) {
    let letter = s.chars().next().unwrap_or(' ');
    match s[1..].chars().next() {
        Some('#') => ((pitch_class(letter) + 1) % 12, &s[2..]),
        Some('b') => ((pitch_class(letter) + 11) % 12, &s[2..]),
        _ => (pitch_class(letter), &s[1..]),
    }
}

fn parse_home(key: &str) -> Home {
    let (tonic, mode) = split_root(key);
    assert!(matches!(mode, "" | "m"), "bad key: {key}");
    Home { tonic, minor: mode == "m" }
}

/// `"F#5"` -> MIDI key; C4 = 60.
pub fn parse_key(s: &str) -> u8 {
    let (pc, octave) = split_root(s);
    let octave: u8 = octave.parse().unwrap_or_else(|_| panic!("bad note: {s}"));
    12 * (octave + 1) + pc
}

/// Pitch classes and bass of a chord symbol.
fn parse_chord(symbol: &str) -> (Vec<u8>, u8) {
    let (name, slash) = symbol.split_once('/').map_or((symbol, None), |(a, b)| (a, Some(b)));
    let (root, quality) = split_root(name);
    let intervals: &[u8] = match quality {
        "" => &[0, 4, 7],
        "m" => &[0, 3, 7],
        "5" => &[0, 7],
        "7" => &[0, 4, 7, 10],
        "maj7" => &[0, 4, 7, 11],
        "m7" => &[0, 3, 7, 10],
        "6" => &[0, 4, 7, 9],
        "m6" => &[0, 3, 7, 9],
        "add9" => &[0, 2, 4, 7],
        "madd9" => &[0, 2, 3, 7],
        "maj9" => &[0, 2, 4, 7, 11],
        "m9" => &[0, 2, 3, 7, 10],
        "sus4" => &[0, 5, 7],
        "sus2" => &[0, 2, 7],
        "7sus4" => &[0, 5, 7, 10],
        "dim7" => &[0, 3, 6, 9],
        "m7b5" => &[0, 3, 6, 10],
        "7b9" => &[0, 1, 4, 7, 10],
        "9" => &[0, 2, 4, 7, 10],
        "69" => &[0, 2, 4, 7, 9],
        "m69" => &[0, 2, 3, 7, 9],
        "m11" => &[0, 2, 3, 5, 7, 10],
        "mmaj7" => &[0, 3, 7, 11],
        "maj7#11" => &[0, 4, 6, 7, 11],
        "7#11" => &[0, 4, 6, 7, 10],
        "add#11" => &[0, 4, 6, 7],
        "7b13" => &[0, 4, 7, 8, 10],
        "dim" => &[0, 3, 6],
        "aug" => &[0, 4, 8],
        "7#5" => &[0, 4, 8, 10],
        "b5" => &[0, 4, 6],
        "7b5" => &[0, 4, 6, 10],
        "sus2sus4" => &[0, 2, 5, 7],
        "9sus4" => &[0, 2, 5, 7, 10],
        "susb9" => &[0, 1, 5, 7],
        "mb6" => &[0, 3, 7, 8],
        _ => panic!("unknown chord: {symbol}"),
    };
    let bass = slash.map_or(root, |b| split_root(b).0);
    (intervals.iter().map(|i| (root + i) % 12).collect(), bass)
}

/// Notes to choose from. Degrees count them from the tonic: in a scale of seven notes 8 is the tonic above, 0 the note below the tonic.
pub struct Scale {
    tonic: u8,
    steps: &'static [u8],
}
impl Scale {
    /// From a tonic such as `"D4"`.
    pub fn new(tonic: &str, mode: &str) -> Self {
        let steps: &[u8] = match mode {
            "major" => &[0, 2, 4, 5, 7, 9, 11],
            "lydian" => &[0, 2, 4, 6, 7, 9, 11],
            "mixolydian" => &[0, 2, 4, 5, 7, 9, 10],
            "mixolydian b6" => &[0, 2, 4, 5, 7, 8, 10],
            "minor" => &[0, 2, 3, 5, 7, 8, 10],
            "minor #4" => &[0, 2, 3, 6, 7, 8, 10],
            "dorian" => &[0, 2, 3, 5, 7, 9, 10],
            "phrygian" => &[0, 1, 3, 5, 7, 8, 10],
            "phrygian dominant" => &[0, 1, 4, 5, 7, 8, 10],
            "harmonic minor" => &[0, 2, 3, 5, 7, 8, 11],
            "pentatonic" => &[0, 2, 4, 7, 9],
            "minor pentatonic" => &[0, 3, 5, 7, 10],
            "whole tone" => &[0, 2, 4, 6, 8, 10],
            _ => panic!("unknown mode: {mode}"),
        };
        Self { tonic: parse_key(tonic), steps }
    }
    pub fn minor(&self) -> bool {
        self.steps.contains(&3)
    }
    fn key(&self, degree: i32) -> i32 {
        let (octave, step) = ((degree - 1).div_euclid(self.steps.len() as i32), (degree - 1).rem_euclid(self.steps.len() as i32));
        self.tonic as i32 + 12 * octave + self.steps[step as usize] as i32
    }
    /// Turns degrees into a melody for `Piece::line`. `#` or `b` behind a degree alters it, `+` joins a chord, `r` rests.
    pub fn sing(&self, degrees: &str) -> String {
        const NAMES: [&str; 12] = ["C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"];
        let note = |d: &str| {
            let (d, shift) = match (d.strip_suffix('#'), d.strip_suffix('b')) {
                (Some(d), _) => (d, 1),
                (_, Some(d)) => (d, -1),
                _ => (d, 0),
            };
            let key = self.key(d.parse().unwrap_or_else(|_| panic!("bad degree: {d}"))) + shift;
            format!("{}{}", NAMES[key as usize % 12], key / 12 - 1)
        };
        let word = |token: &str| {
            let (names, beats) = token.split_once(':').map_or((token, String::new()), |(a, b)| (a, format!(":{b}")));
            if matches!(names, "r" | "|") { token.into() } else { names.split('+').map(note).collect::<Vec<_>>().join("+") + &beats }
        };
        degrees.split_whitespace().map(word).collect::<Vec<String>>().join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn degrees_become_notes() {
        let d = Scale::new("D4", "dorian");
        assert_eq!(d.sing("1:1.5 2:.5 3:2 | r:1 5+8:2 0 7#"), "D4:1.5 E4:.5 F4:2 | r:1 A4+D5:2 C4 C#5");
        assert_eq!(Scale::new("F#3", "pentatonic").sing("6 -1 3b"), "F#4 C#3 A3");
        assert_eq!(parse_home("F#m"), Home { tonic: 6, minor: true });
    }
    #[test]
    fn swing_moves_only_the_off_beats() {
        let mut s = Piece::new(Music::Explore, 90.0, 4, "C");
        s.swing = 0.125;
        s.section("one", "C");
        let drums = s.layer(Layer::new("drums", 0.0));
        s.on(drums).drum(Inst::Rim, 0.5, 0.25, "xxxx............");
        let at: Vec<f32> = s.layers[0].notes.iter().map(|n| n.at).collect();
        assert_eq!(at, [0.0, 0.25, 0.625, 0.75]);
    }
}
