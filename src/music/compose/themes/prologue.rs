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
    s.on(strum).arp(Guitar, 0.40, "D4", 1.0, ". . 0 . 0 0").arp(Guitar, 0.36, "D4", 1.0, ". . 1 . 1 1").arp(Guitar, 0.34, "D4", 1.0, ". . 2 . 2 2");
    s.on(dust).drum(Shaker, 0.36, 1.0, "o.xo.x");

    s.section("steps", "Bm7 | % | E/B | % | Bm7 | % | E/B | % | Gmaj7 | % | D/F# | % | Em7 | % | A7sus4 | %");
    s.on(bed).arp(Guitar, 0.42, "E2", 1.0, "0 . . 2 . . | . . . 3 . .").pad(Pad, 0.30, 2, "A3");
    s.on(picks).arp(Guitar, 0.42, "E2", 1.0, "0 2 3 . 4 3 | . 2 4 . 3 .");
    s.on(pulse).arp(Bass, 0.50, "E1", 1.0, "0 _ 0 . 2 . | 0 _ . 2 . 0");
    s.on(skins).drum(FrameDrum, 0.46, 1.0, "x.tx.t | x.t.xt");
    s.on(strum).arp(Guitar, 0.38, "D4", 1.0, "0 . 0 0 . .").arp(Guitar, 0.34, "D4", 1.0, "1 . 1 1 . .").arp(Guitar, 0.32, "D4", 1.0, "2 . 2 2 . .");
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
    s.on(keys).fade_free(WINDOW);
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
    s.on(strum).arp(Guitar, 0.38, "D4", 1.0, "0 . 0 . 0 .").arp(Guitar, 0.34, "D4", 1.0, "1 . 1 . 1 .").arp(Guitar, 0.32, "D4", 1.0, "2 . 2 . 2 .");
    s.on(dust).drum(Shaker, 0.36, 1.0, "x.oxo.");

    s
}
