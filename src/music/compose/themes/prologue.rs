//! The climb to the Heart of Dawn, a first adventure told by someone who remembers it.
//!
//! The tune steps up, leaps to the fifth and sinks back through the raised fourth: `1 2 5 - | #4 3 2 -`, always long-short-long.
//!
//! - Explore (D lydian, 6/8): a nylon guitar tells it, a wooden flute takes it along. The second tune counts in threes across the bar and opens
//!   a window to F. The Dawn motif lies stretched in the harmonics of "breath".
//! - Temple (D dorian, 6/8): the same tune on a piano in a large, dark room.
//! - Combat (D minor, 12/8 as 3+3+2+2+2): a bar lasts as long as one outside. At the end the tune itself comes running, in its own bright mode.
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

const TUNE: &str = "D5:2 E5:1 A5:3 | G#5:2 F#5:1 E5:3 | F#5:2 E5:1 B4:2 D5:1 | E5:5 r:1
    | D5:2 E5:1 A5:3 | B5:2 A5:1 F#5:2 G#5:1 | A5:2 G#5:1 E5:2 C#5:1 | E5:5 r:1
    | D5:2 E5:1 A5:3 | C#6:2 B5:1 G#5:3 | D6:2 C#6:1 A5:2 F#5:1 | G#5:4 F#5:1 E5:1
    | F#5:2 E5:1 B4:2 D5:1 | E5:2 D5:1 A4:2 C#5:1 | D5:5 r:1 | r:6";

/// Three against two.
const WINDOW: &str = "C5:2 F5:2 A5:2 | G5:4 E5:2 | D5:2 G5:2 B5:2 | A5:4 F5:2 | B4:2 E5:2 G5:2 | C6:4 B5:1 A5:1 | A5:2 F5:2 D5:2 | E5:5 r:1
    | C5:2 F5:2 A5:2 | C6:4 G5:2 | D6:2 B5:2 G5:2 | E6:4 D6:1 C6:1 | D6:2 C6:2 A5:2 | B5:2 G5:2 E5:2 | A5:4 G5:2 | E5:3 C#5:3";

fn explore() -> Piece {
    let verse = "D | E/D | Bm7 | A/C# | D | Bm7 | F#m7 | E | D | C#m7 | Bm7 | E/G# | Gmaj7 | A | D | %";
    let mut s = Piece::new(Music::Explore, 192.0, 6, "D");
    s.entries = vec![0, 24, 64];
    let still = |l: Layer| parts::calm(l).fade(Peril, 0.7, 0.3);
    let bed = s.layer(parts::calm(Layer::new("bed", -8.0).rest().rate(Low).cell(2).wide(0.5).hall(0.45)).fade(Peril, 1.5, 0.2));
    let solo = s.layer(still(Layer::new("guitar", 0.0).cell(4).pan(-0.08).hall(0.35)).fade(Motion, 0.50, 0.20).pass(0, 2).melody());
    let lead = s.layer(still(Layer::new("flute", 0.0).cell(4).pan(0.12).hall(0.45)).fade(Motion, 0.20, 0.50).pass(0, 2).melody());
    let keys = s.layer(still(Layer::new("piano", -1.0).cell(4).pan(-0.15).hall(0.45)).pass(1, 2).melody());
    let turns = s.layer(still(Layer::new("turns", -0.5).cell(4).pan(0.15).hall(0.45)).pass(1, 2).melody());
    let arc = s.layer(still(Layer::new("strings", -0.5).cell(4).pan(-0.12).wide(0.4).hall(0.45)).fade(Motion, 0.20, 0.50).melody());
    let counter = s.layer(still(Layer::new("counter", -7.0).rate(Low).cell(4).pan(0.3).hall(0.45)).fade(Motion, 0.25, 0.55));
    let stars = s.layer(parts::calm(Layer::new("stars", -7.0).rate(Low).cell(4).pan(0.35).hall(0.6)));
    let picks = s.layer(still(Layer::new("picks", -6.0).pan(-0.35).hall(0.25)).fade(Motion, 0.10, 0.40));
    let pulse = s.layer(parts::calm(Layer::new("pulse", -6.0).rate(Low).pan(0.1).hall(0.2)).fade(Motion, 0.20, 0.55));
    let skins = s.layer(still(Layer::new("skins", -7.0).pan(0.15).hall(0.25)).fade(Motion, 0.35, 0.70));
    let strum = s.layer(still(Layer::new("strum", -8.0).pan(-0.45).hall(0.2)).fade(Motion, 0.60, 0.90));
    let dust = s.layer(still(Layer::new("dust", -15.0).rate(High).pan(0.4).hall(0.15)).fade(Motion, 0.65, 0.95));

    const PICK: &str = ". 2 3 4 3 2";
    s.section("open", "Dadd9 | % | % | E/D | Dadd9 | % | E/D | %");
    s.on(bed).arp(Guitar, 0.42, "E2", 1.0, "0 . . 2 . . | . . . . . .").pad(Pad, 0.34, 2, "A3");
    s.on(solo).line(Guitar, 0.56, 0, "r:6 | r:3 D5:2 E5:1 | A5:6 | r:6 | r:6 | r:3 A5:2 G#5:1 | E5:6 | r:6");
    s.on(keys).line(Piano, 0.46, 0, "r:6 | r:3 D5:2 E5:1 | A5:6 | r:6 | r:6 | r:3 A5:2 G#5:1 | E5:6 | r:6");
    s.on(picks).arp(Guitar, 0.40, "E2", 1.0, PICK);
    s.on(pulse).arp(Bass, 0.44, "E1", 1.0, "0 _ . . . .");
    s.on(skins).drum(FrameDrum, 0.40, 1.0, "x....o");

    s.section("tale", verse);
    s.on(bed).arp(Guitar, 0.42, "E2", 1.0, "0 . . 2 . .").pad(Pad, 0.32, 2, "A3");
    s.on(solo).line(Guitar, 0.64, 0, TUNE);
    s.on(lead).line(WoodFlute, 0.62, 0, TUNE);
    s.on(keys).line(Piano, 0.58, 0, TUNE);
    s.on(counter).line(
        Strings,
        0.46,
        0,
        "F#4:6 | E4:3 G#4:3 | A4:3 F#4:3 | E4:3 C#4:3 | D4:6 | F#4:3 D4:3 | C#4:3 E4:3 | B3:3 E4:3
        | F#4:6 | E4:3 G#4:3 | F#4:3 D4:3 | E4:6 | D4:3 B3:3 | C#4:3 E4:3 | F#4:2 E4:1 D4:3 | A3:6",
    );
    s.on(picks).arp(Guitar, 0.40, "E2", 1.0, PICK);
    s.on(pulse).arp(Bass, 0.48, "E1", 1.0, "0 _ . 2 . .");
    s.on(skins).drum(FrameDrum, 0.44, 1.0, "x..t.o | x.tt.o");
    s.on(strum).arp(Guitar, 0.40, "F3", 1.0, ". . 0 . 0 0").arp(Guitar, 0.36, "F3", 1.0, ". . 1 . 1 1").arp(Guitar, 0.34, "F3", 1.0, ". . 2 . 2 2");
    s.on(dust).drum(Shaker, 0.36, 1.0, "o.xo.x");

    s.section("steps", "Bm7 | % | E/B | % | Bm7 | % | E/B | % | Gmaj7 | % | D/F# | % | Em7 | % | A7sus4 | %");
    s.on(bed).arp(Guitar, 0.42, "E2", 1.0, "0 . . 2 . . | . . . 3 . .").pad(Pad, 0.30, 2, "A3");
    s.on(picks).arp(Guitar, 0.42, "E2", 1.0, "0 2 3 . 4 3 | . 2 4 . 3 .");
    s.on(pulse).arp(Bass, 0.50, "E1", 1.0, "0 _ 0 . 2 . | 0 _ . 2 . 0");
    s.on(skins).drum(FrameDrum, 0.46, 1.0, "x.tx.t | x.t.xt");
    s.on(strum).arp(Guitar, 0.38, "F3", 1.0, "0 . 0 0 . .").arp(Guitar, 0.34, "F3", 1.0, "1 . 1 1 . .").arp(Guitar, 0.32, "F3", 1.0, "2 . 2 2 . .");
    s.on(dust).drum(Shaker, 0.34, 1.0, "xo.xo.");
    s.on(stars).line(Celesta, 0.40, 2, "r:3 B5:2 E6:1 | G#5:6").line(Celesta, 0.40, 6, "r:3 E6:2 B5:1 | G#5:6").line(Celesta, 0.40, 10, "r:3 A5:2 D6:1 | F#6:6").line(
        Celesta,
        0.40,
        14,
        "r:3 E6:2 D6:1 | A5:6",
    );
    s.on(counter).hairpin(0.6, 1.0).line(Strings, 0.44, 8, "B3:6 | D4:6 | F#4:6 | A4:6 | G4:6 | B4:6 | A4:6 | D5:3 E5:3");

    s.section("window", "Fmaj9 | % | G/F | Dm7/F | Em7 | Am7 | Dm7 | C/E | Fmaj9 | % | G/B | Am7 | Dm7 | Em7 | A7sus4 | A7");
    s.on(bed).arp(Guitar, 0.42, "E2", 1.0, "0 . . . . .").pad(Pad, 0.34, 3, "G3");
    s.on(solo).line(Guitar, 0.60, 0, WINDOW);
    s.on(stars).line(Celesta, 0.36, 7, "r:3 C6:2 E6:1 | r:6").line(Celesta, 0.36, 14, "r:3 D6:2 A5:1 | C#6:6");
    s.on(arc).hairpin(0.8, 1.05).line(Strings, 0.70, 0, WINDOW);
    s.on(counter).line(
        Horn,
        0.44,
        0,
        "A3:6 | C4:6 | B3:6 | A3:6 | G3:6 | E4:6 | D4:6 | C4:6 | A3:6 | C4:6 | D4:6 | E4:6 | F4:6 | G4:6 | D4:6 | C#4:6",
    );
    s.on(picks).arp(Guitar, 0.42, "E2", 1.0, "0 2 3 4 3 2");
    s.on(pulse).arp(Bass, 0.52, "E1", 1.0, "0 _ _ _ 2 _");
    s.on(skins).drum(FrameDrum, 0.46, 1.0, "x.t.o. | x.t.ot");
    s.on(strum).arp(Guitar, 0.38, "F3", 1.0, "0 . 0 . 0 .").arp(Guitar, 0.34, "F3", 1.0, "1 . 1 . 1 .").arp(Guitar, 0.32, "F3", 1.0, "2 . 2 . 2 .");
    s.on(dust).drum(Shaker, 0.36, 1.0, "x.oxo.");

    // The Dawn motif, one step of it in a bar, and what she left unsaid: G turns minor for a moment.
    s.section("breath", "Dadd9 | % | F#m7 | E/D | G/D | Gm6/D | Dadd9 | %");
    s.on(bed).arp(Guitar, 0.40, "E2", 1.0, "0 . . . . . | . . . 2 . .").pad(Pad, 0.34, 3, "A3");
    s.on(stars).line(Flageolet, 0.50, 0, "D5:4 E5:2 | F#5:6 | A5:4 F#5:2 | E5:6");
    s.on(solo).line(Guitar, 0.54, 4, "r:3 B4:2 D5:1 | Bb4:5 G4:1 | A4:6 | r:6");
    s.on(keys).line(Piano, 0.46, 4, "r:3 B4:2 D5:1 | Bb4:5 G4:1 | A4:6 | r:6");
    s.on(picks).arp(Guitar, 0.34, "E2", 1.0, ". . 2 . 3 .");

    s.section("return", "D/F# | E/G# | Gmaj7 | A | D/F# | Bm7 | F#m7 | E | D | C#m7 | Bm7 | E/G# | Gmaj7 | A | Bm7 | %");
    s.on(bed).arp(Guitar, 0.42, "E2", 1.0, "0 . . 2 . .").pad(Pad, 0.32, 2, "A3");
    s.on(solo).line(Guitar, 0.60, 8, &TUNE[TUNE.find("| D5:2 E5:1 A5:3 | C#6").unwrap() + 2..]);
    s.on(lead).line(WoodFlute, 0.64, 0, TUNE);
    s.on(turns).line(
        WoodFlute,
        0.62,
        0,
        "D5:2 E5:1 A5:2 B5:1 | G#5:1 A5:1 F#5:1 E5:3 | F#5:2 E5:1 B4:1 C#5:1 D5:1 | E5:5 r:1
        | D5:2 E5:1 A5:3 | B5:1 C#6:1 A5:1 F#5:2 G#5:1 | A5:2 G#5:1 E5:2 C#5:1 | E5:5 r:1
        | r:3 D5:1 E5:1 A5:1 | C#6:2 B5:1 G#5:3 | D6:3 C#6:1 A5:1 F#5:1 | G#5:4 F#5:1 E5:1
        | F#5:2 E5:1 B4:2 D5:1 | E5:2 D5:1 A4:2 C#5:1 | D5:5 r:1 | r:6",
    );
    s.on(counter).line(
        Strings,
        0.50,
        0,
        "A4:6 | B4:3 G#4:3 | B4:3 D5:3 | C#5:3 A4:3 | F#4:6 | D4:3 F#4:3 | E4:3 C#4:3 | B3:3 E4:3
        | F#4:6 | E4:3 G#4:3 | F#4:3 A4:3 | B4:6 | B4:3 G4:3 | A4:3 E4:3 | F#4:2 E4:1 D4:3 | D4:6",
    );
    s.on(picks).arp(Guitar, 0.40, "E2", 1.0, PICK);
    s.on(pulse).arp(Bass, 0.50, "E1", 1.0, "0 _ . 2 . .");
    s.on(skins).drum(FrameDrum, 0.44, 1.0, "x..t.o | x.tt.o");
    s.on(strum).arp(Guitar, 0.40, "F3", 1.0, ". . 0 . 0 0").arp(Guitar, 0.36, "F3", 1.0, ". . 1 . 1 1").arp(Guitar, 0.34, "F3", 1.0, ". . 2 . 2 2");
    s.on(dust).drum(Shaker, 0.36, 1.0, "o.xo.x");
    s.on(stars).line(Celesta, 0.36, 14, "r:3 F#5:2 A5:1 | B5:6");

    s.section("home", "Gmaj7 | A | F#m7 | Bm7 | Gmaj7 | E/G# | Dadd9 | %");
    s.on(bed).arp(Guitar, 0.40, "E2", 1.0, "0 . . 2 . . | . . . . . .").pad(Pad, 0.32, 2, "A3");
    let last = "F#5:2 E5:1 B4:2 D5:1 | E5:2 D5:1 A4:2 C#5:1 | C#5:2 E5:1 A5:3 | F#5:5 r:1 | B5:2 A5:1 F#5:2 D5:1 | G#5:2 F#5:1 E5:3 | D5:5 r:1 | r:6";
    s.on(solo).line(Guitar, 0.56, 0, last);
    s.on(lead).hairpin(1.0, 0.75).line(WoodFlute, 0.58, 0, last);
    s.on(keys).line(Piano, 0.50, 0, last);
    s.on(picks).hairpin(1.0, 0.8).arp(Guitar, 0.38, "E2", 1.0, PICK);
    s.on(counter).hairpin(0.9, 0.7).line(Strings, 0.44, 0, "D4:3 B3:3 | C#4:3 E4:3 | A4:3 E4:3 | D4:3 F#4:3 | D5:3 B4:3 | B4:3 G#4:3 | F#4:6 | A4:6");
    s.on(pulse).arp(Bass, 0.46, "E1", 1.0, "0 _ . . . .");
    s.on(skins).drum(FrameDrum, 0.40, 1.0, "x....o");

    parts::edge(&mut s, "D5 | % | % | %", 4, 0.5).line(Tremolo, 0.50, 0, "A5+E6:6 | A5+E6:6 | A5+D6:6 | A5+E6:6");
    parts::heart(&mut s, 1.0, "X.x...");

    // The same wooden drum and guitar, but the fourth has turned into a threat.
    parts::hunted(&mut s, "Dm | % | % | %", 2, 0.25)
        .line(Pizzicato, 0.60, 0, "D3:1 D3 F3 D3 r D3 | D3 D3 G#3 A3 r D3 | D3 D3 F3 D3 r D3 | Bb3 A3 G#3 F3 r D3")
        .octave(-1)
        .line(Piano, 0.50, 0, "D3:1 r:2 D3:1 r:2 | D3:1 r G#3 A3 r:2 | D3:1 r:2 D3:1 r:2 | Bb3:1 A3 G#3 F3 r:2");
    parts::drone(&mut s, 2, 0.4).line(Strings, 0.50, 0, "D2+A2:12").drum(Taiko, 0.36, 1.0, "x.....|...o..");
    parts::chase(&mut s, 2, 0.3)
        .drum(MidDrum, 0.52, 1.0, "x..x.o|x.ox.x")
        .drum(FrameDrum, 0.44, 1.0, ".tt.tt|.tt.tx")
        .drum(Taiko, 0.60, 1.0, "X.....|x..x..")
        .line(Horn, 0.62, 0, "D4:2 E4:1 A4:3 | G#4:2 F4:1 E4:3 | D4:2 E4:1 A4:3 | Bb4:2 A4:1 F4:3");

    wonder(&mut s, "B5:1 E6 F#6 B6:3 | r:3 F#6:1 E6 B5 | E6:1 F#6 B6 E7:3 | r:3 B6:1 F#6 E6", ["E4", "E4+E5"]);
    parts::ache(&mut s, "Dm | % | Gm6/D | % | Bbmaj7/D | % | A7sus4/D | %", 4, 0.5)
        .pad(Pad, 0.42, 3, "F3")
        .arp(Strings, 0.36, "D2", 6.0, "0")
        .line(Strings, 0.62, 0, "D3:2 E3:1 A3:3 | G3:2 F3:1 D3:3 | E3:6 | G3:3 Bb3:3 | A3:6 | F3:2 D3:1 F3:3 | E3:6 | D3:3 E3:3");
    s
}

/// Small lights, and voices on two long notes that fit nearly every chord of the calm pieces.
fn wonder(s: &mut Piece, lights: &str, [first, second]: [&str; 2]) {
    parts::glow(s, "D5 | % | % | %", 4).line(Chime, 0.44, 0, lights).octave(-1).line(Guitar, 0.40, 0, lights);
    parts::voices(s, 4).line(Choir, 0.36, 0, &format!("{first}:12 | {second}:12"));
}

fn temple() -> Piece {
    let tune = "D5:2 E5:1 A5:3 | G5:2 F5:1 E5:3 | F5:2 E5:1 B4:2 D5:1 | E5:5 r:1 | D5:2 E5:1 A5:3 | B5:2 A5:1 F5:2 G5:1 | A5:2 G5:1 E5:2 C5:1 | E5:5 r:1";
    let answer = "D5:2 E5:1 A5:3 | C6:2 B5:1 G5:3 | D6:2 C6:1 A5:2 F5:1 | G5:4 F5:1 E5:1 | F5:2 E5:1 Bb4:2 D5:1 | E5:2 D5:1 A4:2 C#5:1 | D5:5 r:1 | r:6";
    let answered = "Dm | C/E | Bbmaj7 | C | Bbmaj7 | A7 | Dm9 | %";
    let mut s = Piece::new(Music::Temple, 144.0, 6, "Dm");
    let still = |l: Layer| parts::calm(l).fade(Peril, 0.8, 0.4);
    let bed = s.layer(parts::calm(Layer::new("bed", -7.0).rest().rate(Low).cell(2).wide(0.6).hall(0.65)).fade(Peril, 1.5, 0.2));
    let solo = s.layer(still(Layer::new("piano", 0.0).cell(4).pan(-0.1).hall(0.7)).pass(0, 2).melody());
    let reed = s.layer(still(Layer::new("reed", 0.0).rate(Low).cell(4).pan(0.1).hall(0.7)).pass(1, 2).melody());
    let keys = s.layer(still(Layer::new("keys", 0.0).cell(4).pan(-0.1).hall(0.7)).melody());
    let echo = s.layer(still(Layer::new("echo", -6.0).rate(Low).cell(4).pan(0.35).hall(0.8)));
    let air = s.layer(still(Layer::new("flute", -1.5).cell(4).pan(0.2).hall(0.7)).fade(Motion, 0.20, 0.50).melody());
    let low = s.layer(parts::calm(Layer::new("low", -6.0).rate(Low).cell(2).wide(0.6).hall(0.7)).fade(Motion, 0.20, 0.60));
    s.also(low, |l| parts::calm(l).fade(Motion, 0.60, 0.20).fade(Wonder, 0.10, 0.50));
    let picks = s.layer(still(Layer::new("picks", -7.0).pan(-0.35).hall(0.5)).fade(Motion, 0.15, 0.45));
    let pulse = s.layer(parts::calm(Layer::new("pulse", -6.0).rate(Low).pan(0.1).hall(0.35)).fade(Motion, 0.30, 0.65));
    let skins = s.layer(still(Layer::new("skins", -8.0).pan(0.15).hall(0.5)).fade(Motion, 0.45, 0.80));

    s.section("open", "Dm9 | % | Gm6/D | %");
    s.on(bed).pad(Pad, 0.44, 3, "A3").arp(Strings, 0.34, "D2", 6.0, "0");
    s.on(echo).line(Flageolet, 0.44, 0, "r:3 D5:2 E5:1 | A5:6 | r:3 G5:2 E5:1 | D5:6");
    s.on(pulse).arp(Bass, 0.42, "D2", 1.0, "0 _ . . . .");
    s.on(skins).drum(FrameDrum, 0.36, 1.0, "x.....|....to");

    s.section("hall", "Dm | C/E | Bm7b5 | Am/C | Dm7/F | G7 | Am7 | A7sus4");
    s.on(bed).pad(Pad, 0.40, 3, "A3").arp(Strings, 0.34, "D2", 6.0, "0");
    s.on(solo).line(Piano, 0.62, 0, tune);
    s.on(reed).octave(-1).line(WoodFlute, 0.60, 0, tune);
    s.on(echo).line(Flageolet, 0.40, 3, "r:3 C5:2 E5:1").line(Flageolet, 0.40, 7, "r:3 D5:2 E5:1");
    s.on(low).line(Choir, 0.40, 0, "A3:6 | G3:6 | F3:6 | E3:6 | A3:6 | G3:6 | E3:6 | D3:3 E3:3");
    s.on(picks).arp(Guitar, 0.40, "D3", 1.0, "0 . 2 3 . 2");
    s.on(pulse).arp(Bass, 0.46, "D2", 1.0, "0 _ . 2 . .");
    s.on(skins).drum(FrameDrum, 0.40, 1.0, "x....o|x..t.o");

    s.section("dark", "Dm9 | Ebmaj7/D | Dm9 | Ebmaj7/D | Bbmaj7 | Gm7 | Em7b5 | A7sus4");
    s.on(bed).pad(Pad, 0.38, 3, "A3").arp(Strings, 0.38, "A1", 6.0, "0");
    s.on(echo).line(Flageolet, 0.42, 1, "r:3 D5:2 G5:1 | r:6 | r:3 G5:2 Bb5:1 | A5:6 | r:6 | G5:3 E5:3 | D5:6");
    s.on(low).line(Choir, 0.44, 0, "F3+A3:6 | G3+Bb3:6 | F3+A3:6 | G3+Bb3:6 | F3+A3:6 | D3+G3:6 | E3+G3:6 | D3+G3:6");
    s.on(picks).arp(Guitar, 0.38, "D3", 1.0, ". . 2 . 3 .");
    s.on(pulse).arp(Bass, 0.46, "A1", 1.0, "0 _ . 0 . 2");
    s.on(skins).drum(Taiko, 0.34, 1.0, "x.....|x..o..").drum(FrameDrum, 0.34, 1.0, "...t.t");

    s.section("light", "Bbmaj9 | % | C | % | Am7 | Dm7 | Gm7 | A7sus4");
    s.on(bed).hairpin(0.9, 1.1).pad(Pad, 0.40, 3, "G3").arp(Strings, 0.36, "A1", 6.0, "0");
    s.on(air).line(WoodFlute, 0.58, 0, "F4:2 Bb4:2 D5:2 | C5:4 A4:2 | G4:2 C5:2 E5:2 | E5:4 G4:2 | A4:2 C5:2 E5:2 | F5:4 E5:1 D5:1 | D5:2 Bb4:2 G4:2 | A4:6");
    s.on(keys).line(Piano, 0.44, 1, "r:3 F5:2 D5:1 | r:6 | r:3 C6:2 G5:1 | r:6 | r:3 A5:2 F5:1 | r:6 | r:3 E5:2 D5:1");
    s.on(low).line(Choir, 0.40, 0, "D3+F3:6 | D3+A3:6 | E3+G3:6 | E3+C4:6 | E3+C4:6 | F3+A3:6 | D3+Bb3:6 | D3+G3:6");
    s.on(picks).arp(Guitar, 0.40, "D3", 1.0, "0 . 2 . 3 .");
    s.on(pulse).arp(Bass, 0.48, "A1", 1.0, "0 _ _ _ 2 _");
    s.on(skins).drum(FrameDrum, 0.40, 1.0, "x.t.o.");

    s.section("answer", answered);
    s.on(bed).pad(Pad, 0.40, 3, "A3").arp(Strings, 0.34, "D2", 6.0, "0");
    s.on(keys).line(Piano, 0.62, 0, answer);
    s.on(low).line(Choir, 0.40, 0, "A3:6 | G3:6 | F3:6 | E3:6 | D3:6 | E3:6 | F3:6 | A3:6");
    s.on(echo).line(Flageolet, 0.38, 6, "r:3 A5:2 F5:1 | E5:6");
    s.on(picks).arp(Guitar, 0.40, "D3", 1.0, "0 . 2 3 . 2");
    s.on(pulse).arp(Bass, 0.46, "D2", 1.0, "0 _ . 2 . .");
    s.on(skins).drum(FrameDrum, 0.40, 1.0, "x....o|x..t.o");

    s.section("dust", "Dm9 | % | Gm6/D | %");
    s.on(bed).hairpin(1.0, 0.85).pad(Pad, 0.44, 3, "A3").arp(Strings, 0.34, "D2", 6.0, "0");
    s.on(keys).line(Piano, 0.42, 0, "r:6 | r:3 A4:2 D5:1 | Bb4:6 | r:6");
    s.on(pulse).arp(Bass, 0.42, "D2", 1.0, "0 _ . . . .");

    parts::edge(&mut s, "D5 | %", 2, 0.6).line(Tremolo, 0.50, 0, "A5+D6:6 | G5+D6:6");
    parts::heart(&mut s, 1.0, "X.x...");
    parts::hunted(&mut s, "Dm | % | % | %", 2, 0.35)
        .line(Pizzicato, 0.58, 0, "D3:.5 D3 D3 D3 F3 D3 D3:1 r:1 D3:1 | D3:.5 D3 D3 D3 G#3 A3 D3:1 r:1 D3:1 | D3:.5 D3 D3 D3 F3 D3 D3:1 r:1 D3:1 | Bb3:.5 A3 G#3 A3 F3 E3 D3:1 r:1 D3:1")
        .line(Piano, 0.46, 0, "D2:1 r:5 | D2:1 r:1 G#2:1 A2:1 r:2 | D2:1 r:5 | Bb2:1 A2:1 G#2:1 F2:1 r:2");
    parts::drone(&mut s, 2, 0.5).line(Strings, 0.50, 0, "D2+A2:12").drum(Taiko, 0.36, 1.0, "x.....|...o..");
    parts::chase(&mut s, 2, 0.4)
        .drum(MidDrum, 0.52, 0.5, "x..x..x.x.x.")
        .drum(FrameDrum, 0.42, 0.5, ".tt.tt.t.t.t")
        .drum(Taiko, 0.60, 1.0, "X..x..")
        .line(Horn, 0.60, 0, "D4:2 E4:1 A4:3 | G#4:2 F4:1 E4:3 | D4:2 E4:1 A4:3 | Bb4:2 A4:1 F4:3");
    wonder(&mut s, "A5:1 D6 E6 A6:3 | r:3 E6:1 D6 A5 | D6:1 E6 A6 D7:3 | r:3 A6:1 E6 D6", ["D4", "D4+D5"]);
    parts::ache(&mut s, "Dm | Gm6/D | Bbmaj7/D | A7sus4/D", 2, 0.6)
        .pad(Pad, 0.42, 3, "F3")
        .arp(Strings, 0.36, "D2", 6.0, "0")
        .line(Strings, 0.62, 0, "D3:2 E3:1 A3:3 | G3:2 E3:1 Bb3:3 | A3:3 F3:3 | E3:6");
    s
}

/// A tune of two-beat bars, two of them in each bar of four.
fn hurried(tune: &str) -> String {
    tune.split('|').collect::<Vec<_>>().chunks(2).map(|pair| pair.concat()).collect::<Vec<_>>().join("|")
}

fn combat() -> Piece {
    const GALLOP: &str = "0! 0 2 0! 0 2 3! 2 0! 2 3! 2";
    let mut s = Piece::new(Music::Combat, 384.0, 12, "Dm");
    s.loops = vec![(4, 44)];
    let ostinato = s.layer(Layer::new("ostinato", -5.0).pan(-0.2).hall(0.2));
    let bass = s.layer(Layer::new("bass", -5.5).rate(Low).hall(0.1));
    let taiko = s.layer(Layer::new("taiko", -3.5).hall(0.2).fade(Danger, -0.4, 0.30));
    let mids = s.layer(Layer::new("mids", -5.0).pan(-0.1).hall(0.2).fade(Danger, 0.10, 0.40).fade(Wounded, 1.3, 0.6));
    let sticks = s.layer(Layer::new("sticks", -9.0).rate(High).pan(0.3).hall(0.15).fade(Danger, 0.30, 0.60).fade(Wounded, 1.2, 0.5));
    let air = s.layer(Layer::new("air", -9.0).rate(High).pan(0.15).hall(0.25).fade(Danger, 0.05, 0.40));
    let strum = s.layer(Layer::new("strum", -5.0).pan(-0.4).hall(0.2).fade(Danger, -0.2, 0.35));
    let call = s.layer(Layer::new("call", 0.0).cell(2).pan(0.15).hall(0.35).fade(Danger, -0.2, 0.35).fade(Wounded, 1.2, 0.5).melody());
    let shout = s.layer(Layer::new("shout", -3.0).cell(2).pan(-0.15).wide(0.3).hall(0.35).fade(Danger, 0.35, 0.65).fade(Wounded, 1.1, 0.5));
    let chords = s.layer(Layer::new("chords", -8.0).rate(Low).wide(0.8).hall(0.4).fade(Danger, -0.4, 0.3));
    let choir = s.layer(Layer::new("choir", -5.0).rate(Low).cell(2).wide(0.8).hall(0.5).fade(Danger, 0.60, 0.90));
    let stabs = s.layer(Layer::new("stabs", -4.0).pan(0.1).hall(0.3).fade(Danger, 0.70, 0.95));

    let kit = |s: &mut Piece| {
        s.on(ostinato).arp(Spiccato, 0.62, "D3", 1.0, GALLOP);
        s.on(bass).arp(Bass, 0.70, "A1", 1.0, "0! . . 0 . . 0! . 0 . 0 .");
        s.on(taiko).drum(Taiko, 0.90, 1.0, "X..X..X.x.x.|X..X..X.x.xx");
        s.on(mids).drum(MidDrum, 0.58, 1.0, "..x..x..x..x|..x..x..x.xx");
        s.on(sticks).drum(Rim, 0.44, 1.0, "x.ox.ox.x.x.").drum(Shaker, 0.34, 1.0, "oxooxoxoxoxo");
        s.on(strum).arp(Guitar, 0.62, "D3", 1.0, "0! . . 0 . . 0! . 0 . 0 .").arp(Guitar, 0.58, "D3", 1.0, "1! . . 1 . . 1! . 1 . 1 .").arp(
            Guitar,
            0.56,
            "D3",
            1.0,
            "3! . . 3 . . 3! . 3 . 3 .",
        );
        s.on(chords).pad(Strings, 0.38, 3, "A3");
    };
    s.section("call", "Dm | % | Bb | A7");
    kit(&mut s);
    s.on(air).hit(Cymbal, 0.60, 0.0);
    s.on(stabs).line(Brass, 0.70, 0, "D3+A3+D4:1 r:11 | r:12 | Bb2+F3+D4:1 r:11 | A2+E3+C#4:1 r:7 A3+C#4:1 r:1 A3+C#4:1 r:1");

    let theme = "D5:3 E5:3 A5:2 G#5:2 F5:2 | E5:6 r:2 C#5:2 E5:2 | F5:3 D5:3 Bb5:2 A5:2 F5:2 | G5:6 E5:2 F5:2 G5:2
        | D5:3 E5:3 A5:2 G#5:2 F5:2 | G5:3 E5:3 C6:2 Bb5:2 G5:2 | Bb5:3 G5:3 D6:2 C6:2 Bb5:2 | C#6:6 A5:6
        | D5:3 E5:3 A5:2 G#5:2 F5:2 | E5:6 r:2 C#5:2 E5:2 | F5:3 Bb5:3 D6:2 C6:2 Bb5:2 | A5:6 F5:2 G5:2 A5:2
        | Bb5:3 A5:3 G5:2 F5:2 D5:2 | E5:3 G5:3 Bb5:2 A5:2 G5:2 | A5:3 G5:3 E5:2 C#5:2 E5:2 | D5:9 r:3";
    s.section("theme", "Dm | A7 | Bb | C | Dm | C | Gm7 | A7 | Dm | A7 | Bb | F | Gm7 | Em7b5 | A7 | Dm");
    kit(&mut s);
    s.on(call).octave(-1).line(Horn, 0.86, 0, theme);
    s.on(shout).line(Flute, 0.70, 0, theme).line(Strings, 0.66, 0, theme);
    s.on(stabs).line(
        Brass,
        0.70,
        0,
        "D3+A3+D4:1 r:11 | r:6 A2+E3+C#4:1 r:1 A3+C#4:1 r:1 A3+C#4:1 r:1 | Bb2+F3+D4:1 r:11 | r:6 C3+G3+E4:1 r:1 C3+G3:1 r:1 C3+G3+E4:1 r:1
        | D3+A3+F4:1 r:11 | C3+G3+E4:1 r:11 | G2+D3+Bb3:3 r:9 | A2+E3+C#4:3 r:3 A3+C#4:1 r:1 A3+C#4:1 r:1 A3+E4:1 r:1
        | D3+A3+D4:1 r:11 | r:6 A2+E3+C#4:1 r:1 A3+C#4:1 r:1 A3+C#4:1 r:1 | Bb2+F3+D4:1 r:11 | r:6 F3+C4:1 r:1 F3+C4:1 r:1 F3+A3:1 r:1
        | G2+D3+Bb3:3 r:9 | G2+E3+Bb3:3 r:9 | A2+E3+C#4:6 A2+E3+C#4:6 | D3+A3+F4:3 r:9",
    );
    s.on(air).swell_out(0.5);

    s.section("chase", "Gm9 | % | Dm9 | % | Ebmaj7 | % | A7sus4 | A7");
    s.on(ostinato).hairpin(0.85, 1.1).arp(Spiccato, 0.60, "D3", 1.0, "0! 2 3 2 0! 2 3 2 0! 2 3 2");
    s.on(bass).arp(Bass, 0.70, "A1", 1.0, "0! . 0 . 0 . 0! . . 0 . .");
    s.on(taiko).drum(Taiko, 0.88, 1.0, "X.x.x.X..x..|X.x.x.X..x.x");
    s.on(mids).drum(MidDrum, 0.56, 1.0, "...x...x.xx.|...x.x.x.xxx");
    s.on(sticks).hairpin(0.7, 1.1).drum(Rim, 0.42, 1.0, "x.x.x.x..x..").drum(Shaker, 0.34, 1.0, "xoxoxoxooxoo");
    s.on(strum).arp(Guitar, 0.58, "D3", 1.0, "0! . 0 . 0 . 0! . . 0 . .").arp(Guitar, 0.56, "D3", 1.0, "2! . 2 . 2 . 2! . . 2 . .");
    s.on(chords).pad(Strings, 0.40, 3, "A3");
    let climb = "D5:2 G5:2 Bb5:2 A5:3 G5:3 | Bb5:2 D6:2 Bb5:2 G5:6 | A4:2 D5:2 F5:2 E5:3 D5:3 | F5:2 A5:2 F5:2 D5:6
        | Bb4:2 Eb5:2 G5:2 F5:3 D5:3 | G5:2 Bb5:2 D6:2 Eb6:6 | D6:2 A5:2 G5:2 E5:6 | C#5:3 E5:3 A5:6";
    s.on(call).line(Strings, 0.78, 0, climb);
    s.on(shout).octave(-1).line(Horn, 0.74, 0, climb);
    s.on(air).hit(Cymbal, 0.46, 0.0).swell_out(0.62);

    let run = hurried(TUNE);
    let (high, out) = (format!("{run} | {run}"), "D E/D | Bm7 A/C# | D Bm7 | F#m7 E | D C#m7 | Bm7 E/G# | Gmaj7 A | D D");
    s.section("dawn", &format!("{out} | {out}").replace("D D | D", "D D/F# | D"));
    s.on(ostinato).arp(Spiccato, 0.58, "D3", 1.0, "0! 2 3 2! 3 2 0! 2 3 2! 3 2");
    s.on(bass).arp(Bass, 0.70, "A1", 1.0, "0! . 0 2 . 0 0! . 0 2 . 0");
    s.on(taiko).drum(Taiko, 0.90, 1.0, "X..x..X..x.x|X..x..X.xx.x");
    s.on(mids).drum(MidDrum, 0.56, 1.0, "..xx.x..xx.x");
    s.on(sticks).drum(Rim, 0.44, 1.0, "x.ox.ox.ox.o").drum(Shaker, 0.36, 1.0, "xooxooxooxoo");
    s.on(strum).arp(Guitar, 0.60, "D3", 1.0, "0! . 0 0 . 0").arp(Guitar, 0.56, "D3", 1.0, "1! . 1 1 . 1").arp(Guitar, 0.54, "D3", 1.0, "3! . 3 3 . 3");
    s.on(chords).pad(Strings, 0.38, 3, "A3");
    s.on(call).line(Strings, 0.80, 0, &high);
    s.on(shout).octave(-1).line(Horn, 0.76, 0, &high).octave(0).line(Flute, 0.62, 8, &run);
    s.on(choir).pad(Choir, 0.50, 4, "A3");
    s.on(stabs).line(
        Brass,
        0.62,
        0,
        "D3+A3+F#4:3 r:3 D3+G#3+E4:3 r:3 | B2+F#3+D4:3 r:3 C#3+A3+E4:3 r:3 | D3+A3+F#4:3 r:3 B2+F#3+D4:3 r:3 | F#3+C#4:3 r:3 E3+B3:3 G#3+E4:3
        | D3+A3+F#4:3 r:3 C#3+G#3+E4:3 r:3 | B2+F#3+D4:3 r:3 G#2+E3+B3:3 r:3 | G2+D3+B3:3 r:3 A2+E3+C#4:3 r:3 | D3+A3+D4:6 r:6",
    );
    s.on(stabs).octave(-1).line(Brass, 0.74, 8, &run);
    s.on(air).hit(Cymbal, 0.60, 0.0).hit(Cymbal, 0.50, 96.0).swell_out(0.5);

    parts::fight::edge(&mut s, "D5 | %", 2, 0.5).line(Tremolo, 0.50, 0, "A5+D6:24");
    parts::fight::heart(&mut s, 1.0, "X.x...X.x...");
    parts::fight::ache(&mut s, "Dm | % | % | %", 4, 0.6).line(Choir, 0.50, 0, "D3+A3:48").line(Strings, 0.44, 0, "D2:48");
    s
}
