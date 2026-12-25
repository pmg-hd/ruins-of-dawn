//! A small music notation and the accompaniment patterns that turn chord symbols into parts.
//!
//! - Chords: `"Gmaj7 | A7sus4 A7 | %"`: bars split by `|`, chords share the bar evenly, `%` repeats the previous bar.
//! - Melody: `"D5:1.5 E5:.5 F#5:2 | r:1 ..."`: pitch and beats; a missing length repeats the last one, `r` is a rest.
//! - Patterns: one token per step. Numbers climb the notes of the chord from the bass, `.` rests, `!` accents, `_` holds.
//! - Drums: `X` accent, `x` normal, `o` soft, `.` rest; spaces are ignored.
//!
//! Mistakes in the notation panic: `themes` is constant data and the tests build every song.
use super::instruments::Inst;

#[derive(Clone, Copy, Debug)]
pub struct Note {
    /// Beats from the start of the song.
    pub at: f32,
    pub len: f32,
    pub key: u8,
    pub vel: f32,
    pub inst: Inst,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Chord {
    pub at: f32,
    pub len: f32,
    /// Pitch classes from the root up.
    pub tones: Vec<u8>,
    pub bass: u8,
}
impl Chord {
    pub fn contains(&self, key: u8) -> bool {
        self.tones.contains(&(key % 12))
    }
    /// Bass note in the octave above `lowest`, then every chord tone upwards.
    fn ladder(&self, lowest: u8, step: usize) -> u8 {
        let bass = lowest + (self.bass + 12 - lowest % 12) % 12;
        if step == 0 { bass } else { (bass + 1..=127).filter(|&k| self.contains(k)).nth(step - 1).unwrap_or(127) }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Song {
    pub bpm: f32,
    pub meter: usize,
    /// Total length and the point the loop returns to, in beats.
    pub beats: f32,
    pub loop_from: f32,
    /// Start of each section: where a song may be resumed.
    pub sections: Vec<f32>,
    pub notes: Vec<Note>,
    pub chords: Vec<Chord>,
    /// Every instrument that plays, and those needed for the first two sections: enough to start while the rest gets ready.
    pub instruments: Vec<Inst>,
    pub opening: Vec<Inst>,
    /// Copy of the lead parts, for the harmony tests.
    pub melody: Vec<Note>,
    hairpin: (f32, f32),
    octave: i32,
}

impl Song {
    pub fn new(bpm: f32, meter: usize) -> Self {
        Self { bpm, meter, hairpin: (1.0, 1.0), ..Default::default() }
    }

    pub fn beat_secs(&self) -> f32 {
        60.0 / self.bpm
    }

    /// Appends a section with these chords; the parts that follow are written into it.
    pub fn section(&mut self, chords: &str) -> &mut Self {
        let start = self.beats;
        self.sections.push(start);
        self.hairpin = (1.0, 1.0);
        self.octave = 0;
        let bar_len = self.meter as f32;
        let mut previous = String::new();
        for (bar, symbols) in chords.split('|').map(str::trim).enumerate() {
            let symbols = if symbols == "%" { previous.clone() } else { symbols.to_string() };
            let names: Vec<&str> = symbols.split_whitespace().collect();
            let len = bar_len / names.len() as f32;
            for (i, name) in names.iter().enumerate() {
                let at = start + bar as f32 * bar_len + i as f32 * len;
                let (tones, bass) = parse_chord(name);
                self.chords.push(Chord { at, len, tones, bass });
            }
            self.beats += bar_len;
            previous = symbols;
        }
        self
    }

    /// The loop will return to the section being written.
    pub fn loop_here(&mut self) -> &mut Self {
        self.loop_from = self.start();
        self
    }

    /// Dynamics of the parts that follow: velocity factor from the start to the end of the section.
    pub fn hairpin(&mut self, from: f32, to: f32) -> &mut Self {
        self.hairpin = (from, to);
        self
    }

    /// Transposes the melodies that follow by whole octaves.
    pub fn octave(&mut self, n: i32) -> &mut Self {
        self.octave = n;
        self
    }

    /// Main melody: its strong beats must belong to the chord (checked by the tests).
    pub fn lead(&mut self, inst: Inst, vel: f32, melody: &str) -> &mut Self {
        let first = self.notes.len();
        self.line(inst, vel, 0, melody);
        self.melody.extend_from_slice(&self.notes[first..]);
        self
    }

    /// Free line starting `bar` bars into the section.
    pub fn line(&mut self, inst: Inst, vel: f32, bar: usize, melody: &str) -> &mut Self {
        let meter = self.meter as f32;
        let mut len = 1.0;
        for (i, tokens) in melody.split('|').enumerate() {
            let bar_start = (bar + i) as f32 * meter;
            let mut t = 0.0;
            for token in tokens.split_whitespace() {
                let (name, beats) = token.split_once(':').unwrap_or((token, ""));
                if !beats.is_empty() {
                    len = beats.parse().unwrap_or_else(|_| panic!("bad length: {token}"));
                }
                if name != "r" {
                    let key = (parse_key(name) as i32 + 12 * self.octave) as u8;
                    // The first beat of the bar leads, off-beats step back.
                    let accent = if t == 0.0 {
                        1.06
                    } else if t % 1.0 == 0.0 {
                        1.0
                    } else {
                        0.92
                    };
                    self.push(inst, key, bar_start + t, len, vel * accent);
                }
                t += len;
            }
            assert!((t - meter).abs() < 0.01, "bar {} lasts {t} beats: {tokens}", bar + i + 1);
        }
        self
    }

    /// Sustained chords with smooth voice leading, `voices` notes not below `lowest`.
    pub fn pad(&mut self, inst: Inst, vel: f32, voices: usize, lowest: &str) -> &mut Self {
        let lowest = parse_key(lowest);
        let mut previous: Vec<u8> = vec![];
        for c in self.section_chords() {
            let voicing = closest_voicing(&c, voices, lowest, &previous);
            for &key in &voicing {
                self.push(inst, key, c.at - self.start(), c.len, vel);
            }
            previous = voicing;
        }
        self
    }

    /// Repeats a pattern of chord-ladder steps, `step` beats each. Plucked and struck instruments ring until the chord changes.
    pub fn arp(&mut self, inst: Inst, vel: f32, lowest: &str, step: f32, pattern: &str) -> &mut Self {
        let lowest = parse_key(lowest);
        let tokens: Vec<&str> = pattern.split_whitespace().filter(|t| *t != "|").collect();
        let chords = self.section_chords();
        let rings = matches!(inst, Inst::Piano | Inst::Harp | Inst::Celesta | Inst::Bell);
        let start = self.start();
        for i in 0..((self.beats - start) / step + 0.01) as usize {
            let token = tokens[i % tokens.len()];
            if token == "." || token == "_" {
                continue;
            }
            let at = i as f32 * step;
            let Some(c) = chords.iter().rev().find(|c| c.at <= start + at + 0.01) else { continue };
            let held = 1 + (1..tokens.len()).take_while(|k| tokens[(i + k) % tokens.len()] == "_").count();
            let accent = token.ends_with('!');
            let rung = token.trim_end_matches('!').parse().unwrap_or_else(|_| panic!("bad step: {token}"));
            let len = if rings { c.at + c.len - start - at } else { held as f32 * step };
            let weight = if accent {
                1.25
            } else if at % 1.0 == 0.0 {
                1.0
            } else {
                0.86
            };
            self.push(inst, c.ladder(lowest, rung), at, len, vel * weight);
        }
        self
    }

    /// Repeats a drum pattern, `step` beats per character.
    pub fn drum(&mut self, inst: Inst, vel: f32, step: f32, pattern: &str) -> &mut Self {
        let hits: Vec<char> = pattern.chars().filter(|c| !c.is_whitespace() && *c != '|').collect();
        for i in 0..((self.beats - self.start()) / step + 0.01) as usize {
            let weight = match hits[i % hits.len()] {
                'X' => 1.0,
                'x' => 0.72,
                'o' => 0.42,
                _ => continue,
            };
            self.push(inst, 60, i as f32 * step, step, vel * weight);
        }
        self
    }

    /// One hit, `beat` beats into the section (negative counts from its end).
    pub fn hit(&mut self, inst: Inst, vel: f32, beat: f32) -> &mut Self {
        let at = if beat < 0.0 { self.beats - self.start() + beat } else { beat };
        self.push(inst, 60, at, 8.0, vel);
        self
    }

    /// Rolled cymbal that peaks at the end of the section.
    pub fn swell_out(&mut self, vel: f32) -> &mut Self {
        let beats = super::instruments::SWELL_SECS / self.beat_secs();
        self.hit(Inst::Swell, vel, -beats)
    }

    /// Sorts the notes; call once after the last section.
    pub fn finish(mut self) -> Self {
        self.notes.sort_by(|a, b| a.at.total_cmp(&b.at));
        self.melody.sort_by(|a, b| a.at.total_cmp(&b.at));
        let opening_end = self.sections.get(2).copied().unwrap_or(self.beats);
        for n in &self.notes {
            if !self.instruments.contains(&n.inst) {
                self.instruments.push(n.inst);
                if n.at < opening_end {
                    self.opening.push(n.inst);
                }
            }
        }
        self
    }

    #[cfg(test)]
    pub fn chord_at(&self, beat: f32) -> Option<&Chord> {
        self.chords.iter().rev().find(|c| c.at <= beat + 0.01)
    }

    fn start(&self) -> f32 {
        self.sections.last().copied().unwrap_or(0.0)
    }
    fn section_chords(&self) -> Vec<Chord> {
        self.chords.iter().filter(|c| c.at >= self.start()).cloned().collect()
    }
    fn push(&mut self, inst: Inst, key: u8, at: f32, len: f32, vel: f32) {
        let start = self.start();
        let along = at / (self.beats - start).max(1.0);
        let vel = vel * (self.hairpin.0 + (self.hairpin.1 - self.hairpin.0) * along);
        self.notes.push(Note { at: start + at, len, key, vel: vel.min(1.0), inst });
    }
}

/// The stack of neighbouring chord tones that moves least from the previous one.
fn closest_voicing(c: &Chord, voices: usize, lowest: u8, previous: &[u8]) -> Vec<u8> {
    let stack = |from: u8| -> Vec<u8> { (from..=127).filter(|&k| c.contains(k)).take(voices).collect() };
    let options = (lowest..lowest + 12).filter(|&k| c.contains(k)).map(stack);
    let motion = |v: &Vec<u8>| -> i32 {
        if previous.is_empty() {
            return v[0] as i32;
        }
        v.iter().zip(previous).map(|(a, b)| (*a as i32 - *b as i32).abs()).sum()
    };
    options.min_by_key(motion).unwrap_or_default()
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
        "dim" => &[0, 3, 6],
        "dim7" => &[0, 3, 6, 9],
        "m7b5" => &[0, 3, 6, 10],
        "7b9" => &[0, 1, 4, 7, 10],
        _ => panic!("unknown chord: {symbol}"),
    };
    let bass = slash.map_or(root, |b| split_root(b).0);
    (intervals.iter().map(|i| (root + i) % 12).collect(), bass)
}
