//! Kaia's house, sun and time to spare: a guitar says hello, and somebody she likes answers.
//!
//! - Explore (A major, a slow bossa): every hello of the guitar leaps a little further, a sixth, then an octave, and a low clarinet always
//!   answers by step. In the shade, in C, the two sing together. The Dawn motif hides in the clarinet under the second round of the song.
//! - Temple (A major, a waltz): the same hello by lamplight, on the electric piano, with a music box and the clock on the wall.
//! - Combat (A major, a choro): paint is flying. The hello runs off on a flute in short notes, at the pulse of the garden, and a muted
//!   trumpet laughs at it.
use super::Suite;
use crate::{
    music::{
        bank::{Axis::*, Rate::*},
        compose::{
            band::Inst::*,
            parts,
            score::{Layer, Piece},
        },
    },
    types::Music,
};

pub fn suite() -> Suite {
    Suite::new([explore(), temple(), combat()])
}

/// The right hand of a bossa: one chord per bar, struck on and off the beat in a pattern of two bars.
fn strum(chords: &str) -> String {
    let bar = |(i, c): (usize, &str)| {
        let c = c.trim();
        if i % 2 == 0 { format!("{c}:1 r:.5 {c}:1 r:.5 {c}:.75 r:.25") } else { format!("r:1 {c}:1 r:.5 {c}:1 r:.5") }
    };
    chords.split('|').enumerate().map(bar).collect::<Vec<String>>().join(" | ")
}
/// A small guitar that never stops chattering.
fn chatter(chords: &str) -> String {
    let bar = |c: &str| format!("{0}:.5 {0}:.25 {0}:.25 {0}:.5 {0}:.5 {0}:.5 {0}:.25 {0}:.25 {0}:.5 {0}:.5", c.trim());
    chords.split('|').map(bar).collect::<Vec<String>>().join(" | ")
}
/// The thumb, or the bass: root and fifth, the second a little early.
fn stroll(bars: &str) -> String {
    let bar = |bar: &str| {
        let n: Vec<&str> = bar.split_whitespace().collect();
        format!("{}:1.5 {}:.5 {}:1.5 {}:.5", n[0], n[1], n[1], n[2])
    };
    bars.split('|').map(bar).collect::<Vec<String>>().join(" | ")
}

fn explore() -> Piece {
    let song = "Amaj9 | F#m9 | Bm9 | E9sus4 | Amaj9 | F#m9 | Dmaj9 | Dm69 | Amaj9 | F#m9 | Dmaj9 | Dm69 | C#m7 | F#7b9 | Bm9 E9sus4 | A69";
    let hand = strum("G#3+B3+C#4 | E3+A3+C#4 | F#3+A3+C#4 | F#3+A3+B3 | G#3+B3+C#4 | E3+A3+C#4 | F#3+A3+C#4 | F3+A3+B3
        | G#3+B3+C#4 | E3+A3+C#4 | F#3+A3+C#4 | F3+A3+B3 | G#3+B3+C#4 | G3+A#3+C#4 | F#3+A3+B3 | F#3+B3+C#4");
    let high = "C#4+G#4 | C#4+A4 | D4+A4 | D4+B4 | C#4+G#4 | C#4+A4 | C#4+F#4 | D4+F4 | C#4+G#4 | C#4+A4 | C#4+F#4 | D4+F4 | B3+G#4 | C#4+A#4 | D4+A4 | C#4+F#4";
    let thumb = stroll("A2 E2 E2 | F#2 C#3 C#2 | B2 F#2 F#2 | E2 B2 G#2 | A2 E2 G#2 | F#2 C#3 E2 | D2 A2 A2 | D2 A2 B2
        | A2 E2 G#2 | F#2 C#3 E2 | D2 A2 E2 | D2 A2 D2 | C#2 G#2 G#2 | F#2 C#3 C3 | B2 E2 E2 | A2 E2 A2")
    .replace("C3:.5", "C#3:.5")
    .replace("B2:1.5 E2:.5 E2:1.5 E2:.5", "B2:1.5 F#2:.5 E2:1.5 E2:.5");
    let calm = |l: Layer| parts::calm(l).fade(Peril, 0.7, 0.3);
    let mut s = Piece::new(Music::Explore, 92.0, 4, "A");
    s.entries = vec![0, 40];
    s.swing = 0.04;
    let bed = s.layer(parts::calm(Layer::new("bed", -8.0).rest().rate(Low).pan(0.25).hall(0.35)).fade(Peril, 1.5, 0.2));
    let hello = s.layer(calm(Layer::new("hello", 0.0).cell(4).pan(-0.1).hall(0.3)).pass(0, 2).melody());
    let keys = s.layer(calm(Layer::new("keys", 0.0).rate(Low).cell(4).pan(0.12).hall(0.35)).pass(1, 2).melody());
    let voice = s.layer(calm(Layer::new("voice", -0.5).rate(Low).cell(4).pan(0.15).hall(0.4)).melody());
    let duet = s.layer(calm(Layer::new("duet", -0.5).cell(4).pan(-0.1).hall(0.3)).melody());
    let comp = s.layer(calm(Layer::new("comp", -7.0).cell(2).pan(-0.35).hall(0.2)).fade(Motion, 0.05, 0.30));
    let bass = s.layer(calm(Layer::new("bass", -5.0).rate(Low).hall(0.1)).fade(Motion, 0.10, 0.45));
    let brush = s.layer(calm(Layer::new("brush", -11.0).pan(0.2).hall(0.15)).fade(Motion, 0.25, 0.60));
    let inner = s.layer(calm(Layer::new("inner", -9.0).rate(Low).cell(4).wide(0.6).hall(0.45)).fade(Motion, 0.25, 0.55));
    let clave = s.layer(calm(Layer::new("clave", -14.0).cell(2).pan(0.45).hall(0.25)).fade(Motion, 0.45, 0.80));
    let birds = s.layer(calm(Layer::new("birds", -12.0).cell(4).pan(0.55).hall(0.5)).fade(Motion, 0.40, 0.75));
    let run = s.layer(calm(Layer::new("run", -11.0).pan(0.4).hall(0.15)).fade(Motion, 0.70, 1.0));
    let tambourine = s.layer(calm(Layer::new("tambourine", -14.0).rate(High).pan(-0.4).hall(0.15)).fade(Motion, 0.70, 1.0));
    let bossa = "C4:.5 C#4:.5 C4:.5 C#4:.5 C4:.5 C#4:.5 D4:.5 C#4:.5";
    let groove = |s: &mut Piece, bars: usize| {
        s.on(brush).line(Brushes, 0.46, 0, &vec![bossa; bars].join(" | "));
        s.on(clave).drum(Rim, 0.34, 0.5, "x..x..x...x..x..");
        s.on(tambourine).line(HandDrum, 0.34, 0, &vec!["F4:.25 F4 E4 F4 F4 F4 E4 F4 F4 F4 E4 F4 F4 F4 E4 F4"; bars].join(" | "));
    };

    // The garden path: a guitar that has not decided yet what to play.
    s.section("door", "Amaj9 | % | Dmaj9 | Dm69 | Amaj9 | F#m9 | Bm9 | E9sus4");
    s.on(bed).pad(ElectricPiano, 0.34, 3, "B3");
    s.on(comp).line(Guitar, 0.46, 0, &strum("G#3+B3+C#4 | G#3+B3+C#4 | F#3+A3+C#4 | F3+A3+B3 | G#3+B3+C#4 | E3+A3+C#4 | F#3+A3+C#4 | F#3+A3+B3"));
    s.on(comp).line(Guitar, 0.44, 0, &stroll("A2 E2 E2 | A2 E2 C#2 | D2 A2 A2 | D2 A2 B2 | A2 E2 G#2 | F#2 C#3 C#2 | B2 F#2 F#2 | E2 B2 G#2").replace("C#2", "E2").replace("D2", "D3"));
    s.on(voice).line(Chalumeau, 0.46, 3, "r:2 F4:.5 E4:1 r:.5 | r:4 | r:4 | r:4 | r:2.5 B3:.5 C#4:.5 D4:.5");
    s.on(bass).line(Upright, 0.50, 0, &stroll("A1 E2 E2 | A1 E2 C#2 | D2 A2 A1 | D2 A2 B1 | A1 E2 G1 | F#1 C#2 C#2 | B1 F#2 F#1 | E1 B1 G#1").replace("G1", "G#1"));
    groove(&mut s, 8);

    s.section("hello", song);
    let tune = "r:.5 E4:.5 C#5:1.5 B4:.5 A4:.5 B4:.5 | G#4:2.5 r:1.5 | r:4 | r:4
        | r:.5 E4:.5 E5:1.5 D5:.5 C#5:.5 B4:.5 | C#5:.5 A4:2 r:1.5 | r:4 | r:4
        | r:.5 E4:.5 C#5:1.5 B4:.5 A4:.5 B4:.5 | G#4:1 A4:.5 B4:.5 C#5:1.5 r:.5 | r:.5 C#5:.5 A5:1.5 G#5:.5 F#5:.5 E5:.5 | F5:2 E5:.5 D5:1 r:.5
        | r:.5 B4:.5 E5:1 C#5:.5 B4:.5 G#4:1 | A#4:1.5 C#5:.5 E5:1.5 r:.5 | r:.5 D5:.5 C#5:.5 A4:.5 B4:1 F#4:1 | A4:3 r:1";
    s.on(hello).line(Guitar, 0.72, 0, tune);
    s.on(keys).line(ElectricPiano, 0.62, 0, tune);
    s.on(voice).line(
        Chalumeau,
        0.58,
        0,
        "r:4 | r:4 | r:1 D4:.5 F#4:1 E4:.5 C#4:1 | B3:2.5 r:1.5 | r:4 | r:4 | r:1 F#4:.5 A4:1 G#4:.5 E4:1 | F4:2.5 r:1.5",
    );
    s.on(voice).line(Chalumeau, 0.42, 12, "E4:3 D4:1 | C#4:4 | D4:2 A3:2 | C#4:3 r:1");
    s.on(bed).pad(ElectricPiano, 0.32, 3, "B3");
    s.on(comp).line(Guitar, 0.44, 0, &hand);
    s.on(bass).line(Upright, 0.56, 0, &thumb.replace("A2:1.5", "A1:1.5").replace("B2:1.5", "B1:1.5").replace("E2:1.5 B2", "E1:1.5 B1"));
    groove(&mut s, 16);
    s.on(run).line(Guitar, 0.44, 0, &chatter(high));

    // Under the vines, in C: first one voice, then both.
    s.section("shade", "Cmaj9 | % | Am9 | % | Fmaj9 | % | Bm7 | E9sus4 | Cmaj9 | % | Am9 | % | Dm9 | G9sus4 | Bm7b5 | E7b9");
    s.on(voice).line(
        Chalumeau,
        0.62,
        0,
        "G3:1 E4:3 | D4:1 E4:1 B3:1.5 r:.5 | A3:1 G4:3 | E4:1 G4:1 C4:1.5 r:.5 | C4:1 A4:3 | G4:1 A4:1 E4:1.5 r:.5 | D4:1 F#4:1 A4:2 | B4:3 r:1
        | r:1 E4:3 | C4:1 B3:1 G3:1.5 r:.5 | r:1 C5:3 | B4:1 G4:1 G4:1.5 r:.5 | r:1 A4:2 G4:1 | F4:1 E4:1 D4:1.5 r:.5 | r:1 B3:3 | G#3:3 r:1",
    );
    s.on(duet).line(
        Guitar,
        0.62,
        8,
        "r:.5 B4:.5 G5:3 | E5:1 D5:1 B4:1.5 r:.5 | r:.5 C5:.5 A5:3 | G5:1 E5:1 C5:1.5 r:.5 | r:.5 A4:.5 F5:2 E5:1 | D5:1 C5:1 A4:1.5 r:.5 | r:.5 F4:.5 D5:2 B4:1 | F5:1 E5:1 D5:1 B4:1",
    );
    s.on(bed).pad(ElectricPiano, 0.34, 3, "B3");
    s.on(comp).line(
        Guitar,
        0.40,
        0,
        &strum("G3+B3+D4 | G3+B3+D4 | G3+B3+C4 | G3+B3+C4 | G3+A3+C4 | G3+A3+C4 | F#3+A3+B3 | F#3+A3+B3
            | G3+B3+D4 | G3+B3+D4 | G3+B3+C4 | G3+B3+C4 | F3+A3+C4 | F3+A3+C4 | F3+A3+B3 | F3+G#3+B3"),
    );
    s.on(bass).line(
        Upright,
        0.54,
        0,
        &stroll("C2 G2 G1 | C2 G2 B1 | A1 E2 E2 | A1 E2 G1 | F1 C2 C2 | F1 C2 A1 | B1 F#2 F#1 | E1 B1 B1
            | C2 G2 G1 | C2 G2 B1 | A1 E2 E2 | A1 E2 C2 | D2 A2 A1 | G1 D2 D2 | B1 F2 F2 | E1 B1 G#1"),
    );
    s.on(inner).hairpin(0.8, 1.1).line(
        Strings,
        0.42,
        0,
        "D4:4 | B3:4 | C4:4 | E4:4 | E4:4 | C4:4 | D4:4 | D4:4 | G4:4 | G4:4 | E4:4 | E4:4 | F4:4 | D4:4 | D4:4 | D4:2 G#3:2",
    );
    s.on(birds).line(Flute, 0.40, 1, "r:2.5 E6:.25 G6:.25 E6:.5 r:.5").line(Flute, 0.40, 7, "r:1.5 B5:.25 D6:.25 B5:.25 D6:.25 E6:.5 r:1");
    groove(&mut s, 16);
    s.on(run).line(Guitar, 0.44, 0, &chatter("D4+G4 | D4+G4 | C4+G4 | C4+G4 | C4+E4 | C4+E4 | B3+F#4 | B3+F#4 | D4+G4 | D4+G4 | C4+G4 | C4+G4 | C4+F4 | C4+F4 | B3+F4 | B3+G#4"));

    // Siesta.
    s.section("siesta", "Amaj9 | % | Dmaj9 | % | Amaj9 | % | Dm69 | E9sus4");
    s.on(bed).pad(ElectricPiano, 0.38, 3, "B3");
    s.on(comp).line(Guitar, 0.42, 0, "A2:1 E3:1 G#3+C#4:2 | r:4 | D3:1 A3:1 C#4+F#4:2 | r:4 | A2:1 E3:1 G#3+C#4:2 | r:4 | D3:1 A3:1 B3+F4:2 | r:4");
    s.on(voice).line(Flageolet, 0.44, 1, "r:1 E5:.5 C#6:2.5 | r:4 | r:4 | r:4 | r:1 E5:.5 E6:2.5 | r:4 | r:4");
    s.on(bass).line(Upright, 0.46, 0, "A1:4 | r:4 | D2:4 | r:4 | A1:4 | r:4 | D2:4 | E1:4");
    s.on(brush).line(Brushes, 0.44, 0, &["Eb4:2 Eb4:2"; 8].join(" | "));
    s.on(birds).line(Flute, 0.40, 3, "r:1 E6:.25 F#6:.25 E6:.25 C#6:.25 r:2").line(Flute, 0.40, 5, "r:2.5 E6:.25 G#6:.25 E6:.5 r:.5");

    // This time the other one says hello first.
    s.section("again", song);
    s.on(voice).line(
        Chalumeau,
        0.62,
        0,
        "r:.5 E3:.5 C#4:1.5 B3:.5 A3:.5 B3:.5 | G#3:2.5 r:1.5 | r:4 | r:4 | r:.5 E3:.5 E4:1.5 D4:.5 C#4:.5 B3:.5 | C#4:.5 A3:2 r:1.5 | r:4 | r:4
        | A3:3 B3:1 | C#4:3 r:1 | E4:3 C#4:1 | B3:3 r:1 | E4:2.5 r:1.5 | C#4:1.5 E4:.5 G4:1.5 r:.5 | r:.5 F#4:.5 E4:.5 C#4:.5 D4:1 A3:1 | C#4:3 r:1",
    );
    s.on(duet).line(
        Guitar,
        0.68,
        2,
        "r:1 D5:.5 F#5:1 E5:.5 C#5:1 | B4:2 A4:.5 r:1.5 | r:4 | r:4 | r:1 F#4:.5 A4:1 G#4:.5 E5:1 | F5:2.5 r:1.5
        | r:.5 E4:.5 C#5:1.5 B4:.5 A4:.5 B4:.5 | G#4:.5 A4:.5 B4:.5 C#5:2 r:.5 | r:.5 C#5:.5 A5:1.5 G#5:.25 A5:.25 F#5:.5 E5:.5 | F5:2 E5:.5 D5:1 r:.5
        | r:.5 B4:.5 E5:1 C#5:.5 B4:.5 G#4:1 | A#4:1.5 C#5:.5 E5:1.5 r:.5 | r:.5 D5:.5 C#5:.5 A4:.5 B4:1 F#4:1 | A4:3 r:1",
    );
    s.on(bed).pad(ElectricPiano, 0.32, 3, "B3");
    s.on(comp).line(Guitar, 0.42, 0, &hand);
    s.on(bass).line(Upright, 0.56, 0, &thumb.replace("A2:1.5", "A1:1.5").replace("B2:1.5", "B1:1.5").replace("E2:1.5 B2", "E1:1.5 B1"));
    s.on(inner).hairpin(0.8, 1.0).line(Strings, 0.40, 8, "C#4:4 | A3:4 | A3:4 | A3:4 | G#3:4 | A#3:4 | A3:2 B3:2 | B3:4");
    s.on(birds).line(Flute, 0.40, 5, "r:2.5 E6:.25 F#6:.25 E6:.5 r:.5").line(Flute, 0.40, 15, "r:1.5 E6:.25 G#6:.25 E6:.25 C#6:.25 E6:.5 r:1");
    groove(&mut s, 16);
    s.on(run).line(Guitar, 0.44, 0, &chatter(high));

    s.section("stroll", "Amaj9 | Dmaj9 | C#m7 | F#m9 | Bm9 | Dm69 | Amaj9 | E9sus4");
    s.on(bed).pad(ElectricPiano, 0.34, 3, "B3");
    s.on(comp).line(Guitar, 0.46, 0, &strum("G#3+B3+C#4 | F#3+A3+C#4 | G#3+B3+C#4 | E3+A3+C#4 | F#3+A3+C#4 | F3+A3+B3 | G#3+B3+C#4 | F#3+A3+B3"));
    s.on(voice).line(ElectricPiano, 0.48, 1, "r:2.5 E5:.5 C#5:.5 A4:.5 | G#4+B4:1.5 r:2.5 | r:4 | r:2.5 D5:.5 C#5:.5 A4:.5 | F4+B4:1.5 r:2.5 | r:4 | r:4");
    s.on(bass).line(Upright, 0.56, 0, &stroll("A1 E2 C#2 | D2 A2 D2 | C#2 G#2 G#1 | F#1 C#2 C#2 | B1 F#2 C#2 | D2 A2 B1 | A1 E2 E2 | E1 B1 G#1"));
    groove(&mut s, 8);
    s.on(run).line(Guitar, 0.44, 0, &chatter("C#4+G#4 | C#4+F#4 | B3+G#4 | C#4+A4 | D4+A4 | D4+F4 | C#4+G#4 | D4+B4"));

    // E, A and B belong to the song and to the shade. Nobody can get hurt here, so height only tickles.
    parts::edge(&mut s, "Asus2 | %", 2, 0.5)
        .line(Flageolet, 0.48, 0, "E6:.25 r B5 r E6 r B5 r A5 r E6 r B5 r E6 r | E6:.25 r B5 r E6 r A5 r B5 r E6 r A6 r E6 r")
        .line(Tremolo, 0.36, 0, "E5+B5:4 | E5+A5:4");
    parts::heart(&mut s, 0.5, "X.x.....");

    // Hide and seek.
    parts::hunted(&mut s, "Am | %", 2, 0.2)
        .line(Upright, 0.56, 0, "A2:.5 r:.5 C3:.5 r:.5 B2:.5 Bb2:.5 A2:.5 r:.5 | E2:.5 r:.5 G2:.5 r:.5 G#2:.5 r:.5 E2:.5 r:.5")
        .line(Chalumeau, 0.44, 0, "r:3 E3:.25 r:.25 E3:.25 r:.25 | r:3 F3:.25 r:.25 E3:.25 r:.25");
    parts::drone(&mut s, 2, 0.3).line(Chalumeau, 0.40, 0, "A2:4 | G#2:4").drum(FrameDrum, 0.40, 0.5, "x...x...");
    parts::chase(&mut s, 2, 0.2)
        .line(HandDrum, 0.56, 0, &["C4:.5 C#4:.25 C#4:.25 D#4:.5 C#4:.5 C4:.25 C4:.25 C#4:.5 D#4:.5 C#4:.25 C#4:.25"; 2].join(" | "))
        .drum(Rim, 0.40, 0.5, "x..x..x...x..x..")
        .line(MuteBrass, 0.46, 0, "r:2.5 E4:.25 r:.25 F4:.25 E4:.25 C4:.5 | r:2.5 D4:.25 r:.25 D#4:.25 D4:.25 B3:.5");

    parts::glow(&mut s, "Asus2 | % | % | %", 4)
        .line(Celesta, 0.44, 0, "E6:.5 B5 E6 A6:1 B6:1.5 | r:1.5 E6:.5 B6:2 | A6:.5 E6 B5 E6:1 A6:1.5 | r:1.5 B5:.5 E6:2")
        .octave(-1)
        .line(Kalimba, 0.40, 0, "E6:.5 B5 E6 A6:1 B6:1.5 | r:1.5 E6:.5 B6:2 | A6:.5 E6 B5 E6:1 A6:1.5 | r:1.5 B5:.5 E6:2");
    parts::voices(&mut s, 4).line(Choir, 0.34, 0, "E4+B4:8 | E4+A4:8");

    parts::ache(&mut s, "F#m9 | Dmaj9 | Bm7 | E9sus4", 4, 0.5)
        .pad(ElectricPiano, 0.40, 3, "G#3")
        .line(Strings, 0.34, 0, "F#2:4 | D2:4 | B2:4 | E2:4")
        .line(Chalumeau, 0.60, 0, "r:.5 C#3:.5 A3:1.5 G#3:.5 F#3:1 | E3:2.5 r:1.5 | r:.5 B3:.5 A3:1 F#3:1 D3:1 | E3:3 r:1");
    s
}

fn temple() -> Piece {
    let calm = |l: Layer| parts::calm(l).fade(Peril, 0.8, 0.4);
    let mut s = Piece::new(Music::Temple, 76.0, 3, "A");
    s.swing = 0.05;
    let bed = s.layer(parts::calm(Layer::new("bed", -8.0).rest().rate(Low).cell(2).pan(-0.2).hall(0.4)).fade(Peril, 1.5, 0.2));
    let lamp = s.layer(calm(Layer::new("lamp", 0.0).rate(Low).cell(4).pan(0.1).hall(0.4)).melody());
    let music_box = s.layer(calm(Layer::new("box", -7.0).cell(4).pan(0.4).hall(0.55)));
    let reed = s.layer(calm(Layer::new("reed", -3.0).rate(Low).cell(4).pan(-0.15).hall(0.5)).melody());
    let guitar = s.layer(calm(Layer::new("guitar", -7.0).pan(-0.4).hall(0.3)).fade(Motion, 0.10, 0.45));
    let bass = s.layer(calm(Layer::new("bass", -6.0).rate(Low).hall(0.15)).fade(Motion, 0.25, 0.60));
    let clock = s.layer(calm(Layer::new("clock", -16.0).cell(2).pan(0.5).hall(0.3)).fade(Motion, 0.20, 0.55));
    let brush = s.layer(calm(Layer::new("brush", -13.0).pan(0.2).hall(0.2)).fade(Motion, 0.45, 0.80));
    // Two beats of the wall clock to three of the waltz.
    let tick = "C4:1.5 C#4:1.5";
    let house = |s: &mut Piece, bars: usize| {
        s.on(clock).line(Rim, 0.30, 0, &vec![tick; bars].join(" | "));
        s.on(brush).line(Brushes, 0.42, 0, &vec!["C#4:1 C4:1 C4:.5 C4:.5"; bars].join(" | "));
    };

    s.section("lamp", "Dmaj9 | % | C#m7 | % | Dmaj9 | % | E9sus4 | %");
    s.on(bed).pad(ElectricPiano, 0.36, 3, "A3").line(ElectricPiano, 0.34, 0, "D2+A2:6 | C#2+G#2:6 | D2+A2:6 | E2+B2:6");
    s.on(music_box).line(Celesta, 0.42, 0, "r:3 | r:1 F#5:1 A5:1 | G#5:3 | r:3 | r:3 | r:1 F#5:1 A5:1 | B5:3 | r:3");
    s.on(guitar).arp(Guitar, 0.40, "D3", 0.5, "0 . 2 . 3 .");
    house(&mut s, 8);

    s.section("hello", "Dmaj9 | % | C#m7 | % | Bm9 | % | E9sus4 | % | Dmaj9 | % | C#m7 | F#m9 | Dmaj9 | Dm69 | Amaj9 | %");
    s.on(lamp).line(
        ElectricPiano,
        0.62,
        0,
        "r:.5 E4:.5 C#5:2 | B4:.5 A4:.5 B4:1 A4:1 | G#4:3 | r:3 | r:.5 D4:.5 D5:2 | C#5:.5 B4:.5 C#5:1 B4:1 | A4:3 | r:3
        | r:.5 C#5:.5 A5:2 | G#5:.5 F#5:.5 E5:1 F#5:1 | G#5:2 E5:1 | C#5:3 | r:.5 C#5:.5 F#5:1 E5:1 | F5:1 E5:1 D5:1 | C#5:3 | r:3",
    );
    s.on(reed).line(Chalumeau, 0.48, 2, "r:1 E4:1 D#4:1 | E4:2 C#4:1 | r:3 | r:3 | r:1 F#4:1 E4:1 | D4:2 B3:1 | r:3 | r:3 | r:3 | r:3 | r:3 | r:3 | r:1 B3:1 C#4:1 | E4:2 r:1");
    s.on(bed)
        .pad(ElectricPiano, 0.34, 3, "A3")
        .line(ElectricPiano, 0.32, 0, "D2+A2:6 | C#2+G#2:6 | B1+F#2:6 | E2+B2:6 | D2+A2:6 | C#2+G#2:3 F#2+C#3:3 | D2+A2:3 D2+A2:3 | A1+E2:6");
    s.on(guitar).arp(Guitar, 0.40, "B2", 0.5, "0 . 3 . 4 2");
    s.on(bass).line(Upright, 0.48, 0, "D2:2 A1:1 | D2:3 | C#2:2 G#1:1 | C#2:3 | B1:2 F#1:1 | B1:3 | E2:2 B1:1 | E1:3 | D2:2 A1:1 | D2:2 A1:1 | C#2:3 | F#1:3 | D2:3 | D2:2 B1:1 | A1:2 E2:1 | A1:3");
    s.on(music_box).line(Celesta, 0.36, 15, "r:1 E5:.5 G#5:.5 B5:1");
    house(&mut s, 16);

    // The shelf with what she brought from her journeys: every piece remembers something.
    s.section("shelf", "F#m9 | % | Bm9 | % | Gmaj7 | % | C#m7 | F#m9 | Dmaj9 | % | C#m7 | % | Bm9 | Dm69 | E9sus4 | %");
    s.on(music_box).line(
        Celesta,
        0.56,
        0,
        "A5:1 C#6:1 A5:1 | G#5:2 E5:1 | F#5:1 A5:1 F#5:1 | D5:3 | B5:1 D6:1 B5:1 | A5:2 F#5:1 | G#5:1 B5:1 G#5:1 | E5:3
        | F#5:1 A5:1 F#5:1 | E5:2 C#5:1 | E5:1 G#5:1 E5:1 | B4:3 | D5:1 F#5:1 D5:1 | F5:3 | E5:3 | r:3",
    );
    s.on(reed).line(Chalumeau, 0.52, 0, "C#4:3 | A3:3 | D4:3 | B3:3 | D4:3 | B3:3 | E4:3 | C#4:3 | F#4:3 | A4:3 | G#4:3 | E4:3 | D4:3 | F4:3 | F#4:2 E4:1 | D4:3");
    s.on(bed)
        .pad(ElectricPiano, 0.32, 3, "A3")
        .line(ElectricPiano, 0.32, 0, "F#2+C#3:6 | B1+F#2:6 | G2+D3:6 | C#2+G#2:3 F#2+C#3:3 | D2+A2:6 | C#2+G#2:6 | B1+F#2:3 D2+A2:3 | E2+B2:6");
    s.on(guitar).arp(Guitar, 0.40, "B2", 0.5, "0 2 3 4 3 2");
    s.on(bass).line(Upright, 0.48, 0, "F#1:2 C#2:1 | F#1:3 | B1:2 F#1:1 | B1:3 | G1:2 D2:1 | G1:3 | C#2:3 | F#1:3 | D2:2 A1:1 | D2:3 | C#2:2 G#1:1 | C#2:3 | B1:3 | D2:3 | E2:2 B1:1 | E1:3");
    house(&mut s, 16);

    s.section("doze", "Amaj9 | % | Dmaj9 | % | Amaj9 | % | Dm69 | %");
    s.on(bed).hairpin(1.0, 0.85).pad(ElectricPiano, 0.36, 3, "A3").line(ElectricPiano, 0.34, 0, "A1+E2:6 | D2+A2:6 | A1+E2:6 | D2+A2:6");
    s.on(lamp).line(ElectricPiano, 0.48, 1, "r:.5 E4:.5 C#5:2 | r:3 | r:3 | r:3 | r:.5 E4:.5 E5:2 | r:3 | r:3");
    s.on(music_box).line(Celesta, 0.40, 3, "r:1 F#5:1 A5:1 | r:3 | r:3 | r:3 | r:1 F5:1 A5:1");
    house(&mut s, 8);

    parts::edge(&mut s, "Asus2 | %", 2, 0.5)
        .line(Flageolet, 0.48, 0, "E6:.25 r B5 r E6 r B5 r A5 r E6 r | E6:.25 r B5 r E6 r A5 r B5 r A6 r")
        .line(Tremolo, 0.36, 0, "E5+B5:3 | E5+A5:3");
    parts::heart(&mut s, 0.5, "X.x...");
    parts::hunted(&mut s, "Am | %", 2, 0.2)
        .line(Upright, 0.56, 0, "A2:.5 r:.5 C3:.5 r:.5 B2:.5 Bb2:.5 | A2:.5 r:.5 G#2:.5 r:.5 E2:.5 r:.5")
        .line(Chalumeau, 0.44, 0, "r:2 E3:.25 r:.25 E3:.25 r:.25 | r:2 F3:.25 r:.25 E3:.25 r:.25");
    parts::drone(&mut s, 2, 0.3).line(Chalumeau, 0.40, 0, "A2:3 | G#2:3").drum(FrameDrum, 0.40, 0.5, "x.....");
    parts::chase(&mut s, 2, 0.2)
        .line(HandDrum, 0.56, 0, &["C4:.5 C#4:.25 C#4:.25 D#4:.5 C#4:.5 C4:.5 C#4:.25 C#4:.25"; 2].join(" | "))
        .line(MuteBrass, 0.46, 0, "r:1.5 E4:.25 r:.25 F4:.25 E4:.25 C4:.5 | r:1.5 D4:.25 r:.25 D#4:.25 D4:.25 B3:.5");
    parts::glow(&mut s, "Asus2 | % | % | %", 4)
        .line(Celesta, 0.44, 0, "E6:.5 B5 E6 A6:1.5 | r:1.5 B6:1.5 | A6:.5 E6 B5 E6:1.5 | r:1.5 B5:.5 E6:1")
        .octave(-1)
        .line(Kalimba, 0.40, 0, "E6:.5 B5 E6 A6:1.5 | r:1.5 B6:1.5 | A6:.5 E6 B5 E6:1.5 | r:1.5 B5:.5 E6:1");
    parts::voices(&mut s, 4).line(Choir, 0.34, 0, "E4+B4:6 | E4+A4:6");
    parts::ache(&mut s, "F#m9 | Dmaj9 | Bm7 | E9sus4", 4, 0.5)
        .pad(ElectricPiano, 0.40, 3, "G#3")
        .line(Strings, 0.34, 0, "F#2:3 | D2:3 | B2:3 | E2:3")
        .line(Chalumeau, 0.60, 0, "r:.5 C#3:.5 A3:2 | G#3:1 F#3:1 E3:1 | r:.5 B3:.5 A3:1 F#3:1 | E3:2 r:1");
    s
}

fn combat() -> Piece {
    let mut s = Piece::new(Music::Combat, 184.0, 4, "A");
    s.loops = vec![(4, 48)];
    let strings = s.layer(Layer::new("cavaquinho", -5.0).pan(-0.35).hall(0.15));
    let bass = s.layer(Layer::new("bass", -4.0).rate(Low).hall(0.1));
    let surdo = s.layer(Layer::new("surdo", -4.0).rate(Low).hall(0.2).fade(Danger, -0.4, 0.30));
    let skins = s.layer(Layer::new("skins", -4.5).hall(0.15).pan(0.25).fade(Danger, 0.10, 0.40).fade(Wounded, 1.3, 0.6));
    let snare = s.layer(Layer::new("snare", -9.0).hall(0.2).pan(-0.15).fade(Danger, 0.30, 0.60).fade(Wounded, 1.2, 0.5));
    let clave = s.layer(Layer::new("clave", -11.0).cell(2).pan(0.45).hall(0.2).fade(Danger, 0.05, 0.40));
    let lead = s.layer(Layer::new("lead", 0.0).cell(4).pan(0.05).hall(0.3).fade(Danger, -0.2, 0.35).fade(Wounded, 1.2, 0.5).melody());
    let twin = s.layer(Layer::new("twin", -6.0).cell(4).pan(-0.25).hall(0.25).fade(Danger, 0.20, 0.50).fade(Wounded, 1.2, 0.5));
    let laugh = s.layer(Layer::new("laugh", -2.0).cell(4).pan(0.3).hall(0.3).fade(Danger, 0.35, 0.65).fade(Wounded, 1.1, 0.5));
    let low = s.layer(Layer::new("low", -8.0).rate(Low).cell(2).hall(0.3).fade(Danger, 0.45, 0.75));
    let stabs = s.layer(Layer::new("stabs", -6.0).rate(Low).cell(2).pan(-0.1).hall(0.25).fade(Danger, 0.60, 0.90));
    let samba = |s: &mut Piece, bars: usize| {
        s.on(surdo).drum(Taiko, 0.86, 0.5, "o...X...|o...X.x.");
        s.on(skins).line(HandDrum, 0.70, 0, &vec!["C4:.5 D4:.5 C#4:.5 D#4:.5 C4:.5 C#4:.5 D4:.5 D#4:.5"; bars].join(" | "));
        s.on(snare).line(FieldDrum, 0.44, 0, &vec!["C4:.5 E4:.25 E4:.25 C4:.5 C4:.5 E4:.5 C4:.5 E4:.25 E4:.25 C4:.5"; bars].join(" | "));
        s.on(clave).drum(Rim, 0.50, 0.5, "x.x.xx.x|.x.x.xx.");
    };
    let walk = "0! . . 2 2! . 0 .";

    s.section("bell", "A6 | % | Bm7 | E7");
    s.on(strings).line(Guitar, 0.60, 0, &chatter("E4+A4+C#5 | E4+A4+C#5 | D4+F#4+A4 | D4+G#4+B4"));
    s.on(bass).arp(Upright, 0.68, "E1", 0.5, walk);
    s.on(stabs).line(SqueezeBox, 0.70, 0, "C#4+E4+A4:.5 r:3.5 | r:4 | D4+F#4+A4:.5 r:3.5 | D4+G#4+B4:.5 r:1 D4+G#4+B4:.5 r:2");
    samba(&mut s, 4);

    let hello = "r:.5 E5:.5 C#6:.5 B5 A5 B5 G#5 A5 | F#5:.5 G#5 A5 F#5 E5:1 r:1 | r:.5 F#5:.5 D6:.5 C#6 B5 C#6 A5 B5 | G#5:.5 A5 B5 G#5 E5:1 r:1
        | r:.5 E5:.5 E6:.5 D6 C#6 D6 B5 C#6 | A5:.5 B5 C#6 A5 F#5:1 r:1 | r:.5 F#5:.5 B5:.5 A#5 B5 D6 C#6 B5 | A5:1 G#5:1 E5:1 r:1
        | r:.5 E5:.5 C#6:.5 B5 A5 B5 G#5 A5 | F#5:.5 G#5 A5 F#5 E5:1 r:1 | r:.5 C#6:.5 A6:.5 G#6 F#6 G#6 E6 F#6 | F6:1 D6:.5 B5 A5:1 r:1
        | r:.5 E5:.5 C#6:.5 A5 E6 C#6 A5 E5 | F#5:.5 A#5 C#6 E6 D6:.5 C#6 A#5:1 | B5:.5 D6 F#6 D6 B5 G#5 E5 G#5 | A5:1 C#6:.5 E6 A5:1 r:1";
    s.section("chorinho", "A6 | F#m7 | Bm7 | E7 | A6 | F#m7 | Bm7 | E7 | A6 | F#m7 | Dmaj7 | Dm6 | A/C# | F#7 | Bm7 E7 | A6");
    s.on(lead).line(Flute, 0.82, 0, hello);
    s.on(twin).octave(-1).line(Guitar, 0.74, 0, hello);
    s.on(laugh).line(
        MuteBrass,
        0.74,
        0,
        "r:4 | r:2.5 C#5:.5 A4:.5 F#4:.5 | r:4 | r:2.5 D5:.5 B4:.5 G#4:.5 | r:4 | r:2.5 C#5:.5 C5:.5 C#5:.5 | r:4 | r:2 B4:.25 D5 B4 D5 E5:1
        | r:4 | r:2.5 C#5:.5 A4:.5 F#4:.5 | r:4 | r:2.5 F5:.5 D5:.5 B4:.5 | r:4 | r:4 | r:4 | r:2.5 E5:.5 D#5:.5 E5:.5",
    );
    s.on(strings).line(
        Guitar,
        0.56,
        0,
        &chatter("E4+A4+C#5 | E4+A4+C#5 | D4+F#4+A4 | D4+G#4+B4 | E4+A4+C#5 | E4+A4+C#5 | D4+F#4+A4 | D4+G#4+B4
            | E4+A4+C#5 | E4+A4+C#5 | D4+F#4+A4 | D4+F4+A4 | E4+A4+C#5 | E4+A#4+C#5 | D4+F#4+B4 | E4+A4+C#5"),
    );
    s.on(bass).arp(Upright, 0.68, "E1", 0.5, walk);
    s.on(low).line(LowBrass, 0.60, 7, "r:2 E3:1 E2:1").line(LowBrass, 0.60, 14, "B2:1 r:1 E2:1 r:1 | A2:1 r:3");
    s.on(stabs).line(SqueezeBox, 0.64, 0, &["r:2.5 C#4+E4+A4:.5 r:1 | r:4 | r:2.5 D4+F#4+A4:.5 r:1 | r:4"; 2].join(" | "));
    s.on(stabs).line(SqueezeBox, 0.64, 8, "r:2.5 C#4+E4+A4:.5 r:1 | r:4 | r:2.5 C#4+F#4+A4:.5 r:1 | D4+F4+B4:1 r:3 | r:2.5 C#4+E4+A4:.5 r:1 | C#4+E4+A#4:1 r:3 | D4+F#4+B4:.5 r:1.5 D4+G#4+B4:.5 r:1.5 | C#4+E4+A4:.5 r:3.5");
    samba(&mut s, 16);

    // Two bars each, and nobody waits for the other to finish.
    s.section("duel", "D7 | % | A7 | % | D7 | % | C#7 | F#7 | B7 | % | E7 | %");
    s.on(laugh).line(
        MuteBrass,
        0.84,
        0,
        "F#4:1 A4:.5 C5:1 A4:.5 F#4:.5 A4:.5 | D5:1.5 C5:.5 A4:1 r:1 | r:4 | r:4 | F#4:1 A4:.5 C5:1 D5:.5 F#5:.5 D5:.5 | C5:1.5 A4:.5 F#4:1 r:1 | r:4 | r:4
        | D#4:1 F#4:.5 A4:1 B4:.5 D#5:.5 B4:.5 | A4:1.5 F#4:.5 D#4:1 r:1 | r:4 | r:2 E5:.5 D#5 E5 r",
    );
    s.on(lead).line(
        Flute,
        0.84,
        2,
        "C#6:.5 E6 G6 E6 C#6 A5 C#6 E6 | A6:1 G6:.5 E6:1 C#6:.5 A5:1 | r:4 | r:4 | C#6:.5 F6 G#6 F6 B5 G#5 B5 C#6 | A#5:.5 C#6 E6 C#6 F#6:1 E6:1 | r:4 | r:4
        | G#5:.5 B5 D6 E6 G#6 E6 D6 B5 | G#6:.5 F#6 E6 D6 B5 G#5 E5:1",
    );
    s.on(twin).line(Guitar, 0.70, 2, "A4:.5 r A4 r A4 r A4 r | C#5:1 r:3 | r:4 | r:4 | G#4:.5 r G#4 r G#4 r G#4 r | A#4:1 r:3 | r:4 | r:4 | E4:.5 r E4 r E4 r E4 r | B4:1 r:3");
    s.on(strings).line(
        Guitar,
        0.52,
        0,
        &chatter("F#4+A4+C5 | F#4+A4+C5 | E4+G4+C#5 | E4+G4+C#5 | F#4+A4+C5 | F#4+A4+C5 | F4+G#4+B4 | E4+A#4+C#5 | D#4+F#4+A4 | D#4+F#4+A4 | D4+G#4+B4 | D4+G#4+B4"),
    );
    s.on(bass).arp(Upright, 0.70, "E1", 0.5, "0! . 2 . 3! . 2 .");
    s.on(low).line(LowBrass, 0.66, 0, "D2:1 r:3 | r:4 | A2:1 r:3 | r:4 | D2:1 r:3 | r:4 | C#3:1 r:3 | F#2:1 r:3 | B2:1 r:3 | r:4 | E2:1 r:3 | E2:1 r:1 E2:.5 r:1.5");
    s.on(stabs).line(SqueezeBox, 0.66, 0, "r:4 | r:3 C4+F#4+A4:.5 r:.5 | r:4 | r:3 C#4+G4+A4:.5 r:.5 | r:4 | r:3 C4+F#4+A4:.5 r:.5 | r:4 | r:3 C#4+E4+A#4:.5 r:.5 | r:4 | r:3 D#4+F#4+A4:.5 r:.5 | r:4 | r:3 D4+G#4+B4:.5 r:.5");
    samba(&mut s, 12);

    // The sun comes out in D, and for a moment nobody is counting hits.
    let truce = "r:1 A5:1 F#6:2 | E6:1 D6:.5 C#6:.5 B5:1 C#6:1 | A5:3 r:1 | r:4 | r:1 B5:1 G6:2 | F#6:1 E6:.5 D6:.5 C#6:1 D6:1 | B5:3 r:1 | r:2 C#6:.5 D6 E6 F#6
        | G6:1.5 F#6:.5 E6:1 D6:1 | C#6:1.5 D6:.5 E6:1 A5:1 | F#6:1.5 E6:.5 D6:1 C#6:1 | B5:3 r:1 | r:1 B5:1 G6:1 F#6:1 | E6:1 D6:1 B5:1 G#5:1 | A5:1 C#6:.5 D#6 E6:1 F6:1 | E6:2 r:2";
    s.section("truce", "Dmaj7 | % | F#m7 | % | Em7 | % | G6 | A7 | Em7 | A7 | Dmaj7 | Bm7 | Em7 | E7 | A7 | E7");
    s.on(lead).line(Flute, 0.84, 0, truce);
    s.on(twin).octave(-1).line(Guitar, 0.72, 0, truce);
    s.on(laugh).line(
        MuteBrass,
        0.60,
        0,
        "F#4:4 | A4:4 | C#5:2 A4:2 | E4:4 | G4:4 | B4:4 | D5:2 B4:2 | G4:4 | B4:4 | G4:4 | F#4:4 | D4:4 | G4:4 | G#4:4 | A4:1 r:1 C#5:1 r:1 | D5:.5 B4 G#4 E4 r:2",
    );
    s.on(strings).line(
        Guitar,
        0.52,
        0,
        &chatter("F#4+A4+C#5 | F#4+A4+C#5 | E4+A4+C#5 | E4+A4+C#5 | G4+B4+D5 | G4+B4+D5 | G4+B4+D5 | E4+G4+C#5
            | G4+B4+D5 | E4+G4+C#5 | F#4+A4+C#5 | F#4+A4+D5 | G4+B4+D5 | D4+G#4+B4 | E4+G4+C#5 | D4+G#4+B4"),
    );
    s.on(bass).arp(Upright, 0.68, "E1", 0.5, walk);
    s.on(low).line(LowBrass, 0.50, 0, "D3:4 | A2:4 | F#2:4 | A2:4 | E3:4 | B2:4 | G2:4 | A2:4 | E3:4 | A2:4 | D3:4 | B2:4 | E3:4 | E2:4 | A2:1 r:1 A2:1 r:1 | E2:1 r:3");
    s.on(stabs).line(SqueezeBox, 0.56, 0, &["r:1.5 F#4+A4+C#5:.5 r:2 | r:4 | r:1.5 E4+A4+C#5:.5 r:2 | r:4 | r:1.5 G4+B4+D5:.5 r:2 | r:4 | r:1.5 G4+B4+D5:.5 r:2 | r:4"].join(" | "));
    s.on(stabs).line(SqueezeBox, 0.56, 8, "r:1.5 G4+B4+D5:.5 r:2 | r:4 | r:1.5 F#4+A4+C#5:.5 r:2 | r:4 | r:1.5 G4+B4+D5:.5 r:2 | r:4 | C#4+G4+A4:.5 r:1.5 C#4+G4+A4:.5 r:1.5 | D4+G#4+B4:.5 r:3.5");
    samba(&mut s, 16);

    parts::fight::edge(&mut s, "Asus2 | %", 2, 0.4).line(Tremolo, 0.44, 0, "E5+B5:8").line(Flageolet, 0.50, 0, "E6:.5 B5 E6 B5 A5 E6 B5 E6 | E6:.5 B5 E6 A5 B5 E6 A6 E6");
    parts::fight::heart(&mut s, 0.5, "X.x.....");
    parts::fight::ache(&mut s, "A5 | % | % | %", 4, 0.5).line(Chalumeau, 0.56, 0, "E3:3 r:1 | A3:3 r:1 | G#3:3 r:1 | E3:3 r:1").line(Strings, 0.40, 0, "A2+E3:16");
    s
}
