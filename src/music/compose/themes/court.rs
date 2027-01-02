//! The sunken court: a riddle beside still water.
//!
//! The question climbs in whole tones, C D E F#, and waits. The answer comes down in C minor, and the E is an E flat again, as if one had seen
//! it in the water. In "mirror" the question itself is heard upside down.
//!
//! - Explore (C minor and whole tones, 5/4): a low reed asks, harmonics drip. In "depth" the E stays an E, and the sky opens
//!   over C major. Who walks sets a clockwork going.
//! - Temple (the same, 5/4, slower): the question in glass, and below it the reed gives back the reflection, a bar later.
//! - Combat (C minor, twice the tempo of Explore, 3+2+3+2 quavers): the clockwork has the riddle now and hammers it out on a piano.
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

const ASK: &str = "C4:1 D4:.5 E4:.5 F#4:3 | G4:2 Eb4:1 C4:2 | Bb3:1 C4:.5 D4:.5 E4:3 | F4:2 D4:1 Ab3:2
    | C4:1 D4:.5 E4:.5 F#4:2 Bb4:1 | C5:3 Ab4:2 | G4:2 F4:1 Eb4:2 | D4:4 r:1";
const ASK_OVER: &str = "C7b5 | Cm | Bb7b5 | Fm6 | C7b5 | Abmaj7 | Cm/G | G7sus4";

/// The question and its reflection in one line, and the way home.
const SOLVE: &str = "C4:1 D4:.5 E4:.5 F#4:3 | G4:2 Bb4:1 D5:2 | C5:1 Bb4:.5 Ab4:.5 F#4:3 | G4:2 Eb4:1 C4:2
    | F4:2 Ab4:1 C5:2 | D5:1 C5:.5 Ab4:.5 F4:3 | Eb4:2 D4:1 B3:2 | C4:4 r:1";
const SOLVE_OVER: &str = "C7b5 | Ebmaj7 | Ab7b5 | Cm/G | Fm7 | Dm7b5 | G7#5 | Cm";

const MIRROR: &str = "C5:1 Bb4:.5 Ab4:.5 F#4:3 | G4:2 Bb4:1 C5:2 | D5:1 C5:.5 Bb4:.5 Ab4:3 | G4:2 Eb4:1 Bb4:2
    | Eb5:1 D5:.5 C5:.5 Ab4:3 | F4:2 Ab4:1 C5:2 | D5:2 C5:1 B4:2 | G4:2 C4:2 r:1";
const MIRROR_OVER: &str = "Ab7b5 | Cm7 | Bb7b5 | Ebmaj7 | Abmaj7 | Fm7 | G7b9 | Cm";

fn explore() -> Piece {
    let mut s = Piece::new(Music::Explore, 69.0, 5, "Cm");
    s.entries = vec![0, 20];
    let still = |l: Layer| parts::calm(l).fade(Peril, 0.7, 0.3);
    let bed = s.layer(parts::calm(Layer::new("water", -7.0).rest().rate(Low).cell(2).wide(0.6).hall(0.6)).fade(Peril, 1.5, 0.2));
    let drops = s.layer(parts::calm(Layer::new("drops", -8.0).rest().rate(Low).pan(0.35).hall(0.7)).fade(Peril, 0.7, 0.3));
    let reed = s.layer(still(Layer::new("reed", 0.0).rate(Low).cell(4).pan(-0.1).hall(0.5)).pass(0, 2).melody());
    let glass = s.layer(still(Layer::new("glass", -1.0).rate(Low).cell(4).pan(0.15).hall(0.65)).pass(1, 2).melody());
    let under = s.layer(still(Layer::new("under", -5.0).rate(Low).cell(4).pan(-0.2).hall(0.5)).fade(Motion, 0.20, 0.50).pass(1, 2));
    let far = s.layer(still(Layer::new("far", -2.0).rate(Low).cell(4).pan(0.2).hall(0.7)).melody());
    let strings = s.layer(still(Layer::new("strings", -7.0).rate(Low).cell(4).wide(0.6).hall(0.5)).fade(Motion, 0.25, 0.55));
    let clock = s.layer(still(Layer::new("clock", -6.0).pan(0.25).hall(0.25)).fade(Motion, 0.12, 0.45));
    let bass = s.layer(parts::calm(Layer::new("bass", -6.0).rate(Low).hall(0.15)).fade(Motion, 0.30, 0.65));
    let skins = s.layer(still(Layer::new("skins", -8.0).pan(-0.15).hall(0.3)).fade(Motion, 0.40, 0.75));
    let wheels = s.layer(still(Layer::new("wheels", -9.0).pan(-0.4).hall(0.35)).fade(Motion, 0.65, 0.95));

    s.section("open", "Cm9 | % | C7b5 | %");
    s.on(bed).pad(Glass, 0.40, 2, "G3").arp(Pad, 0.40, "C3", 5.0, "0");
    s.on(drops).line(Flageolet, 0.44, 0, "r:1 G5:1 r:1.5 D6:1.5 | r:2 C6:3 | r:1 F#5:1 r:1.5 E6:1.5 | r:3 C6:2");
    s.on(clock).drum(Rim, 0.34, 0.5, "x..o......|..x..o....");
    s.on(bass).arp(Bass, 0.40, "C2", 1.0, "0 _ . . .");

    s.section("riddle", ASK_OVER);
    s.on(bed).pad(Glass, 0.36, 2, "G3").arp(Pad, 0.40, "F2", 5.0, "0");
    s.on(reed).line(Chalumeau, 0.56, 0, ASK);
    s.on(glass).octave(1).line(Glass, 0.56, 0, ASK);
    s.on(under).line(Chalumeau, 0.42, 0, "r:5 | r:2 C3:1 Eb3:2 | r:5 | r:2 F3:1 Ab3:2 | r:5 | r:2 Ab3:1 Eb3:2 | G3:3 Eb3:2 | G3:2 F3:3");
    s.on(drops).line(Flageolet, 0.40, 0, "r:5 | r:3.5 Eb6:1.5 | r:5 | r:3.5 D6:1.5 | r:5 | r:3.5 G5:1.5 | r:5 | r:2.5 G5:1 C6:1.5");
    s.on(strings).line(Strings, 0.40, 0, "E3+Bb3:5 | Eb3+G3:5 | D3+Ab3:5 | F3+Ab3:5 | E3+Bb3:5 | Eb3+G3:5 | Eb3+G3:5 | F3+C4:5");
    s.on(clock).drum(Rim, 0.34, 0.5, "x..o.x..o.").arp(Pizzicato, 0.44, "C3", 1.0, "0 . 2 . 3");
    s.on(bass).arp(Bass, 0.44, "F1", 1.0, "0 _ . 2 _");
    s.on(skins).drum(FrameDrum, 0.40, 0.5, "x.....o...|x...t.o...");
    s.on(wheels).arp(Celesta, 0.36, "C5", 0.5, "0 . 3 . 4 2 . 3 . .");

    // Another answer: the E was no mistake.
    s.section("depth", "C7b5 | Cmaj7/G | Cmaj7#11 | % | Am6 | Cmaj7/E | Abmaj7#11 | G7sus4");
    s.on(bed).pad(Glass, 0.38, 2, "G3").arp(Pad, 0.44, "G2", 5.0, "0");
    s.on(far).octave(1).line(Glass, 0.50, 0, "C4:1 D4:.5 E4:.5 F#4:3 | G4:2 E4:1 B3:2 | r:5 | r:5 | E4:1 F#4:.5 G4:.5 C5:3 | B4:2 G4:1 E4:2 | r:5 | r:5");
    s.on(drops).line(Flageolet, 0.44, 0, "r:5 | r:5 | r:1 B5:.5 G5:.5 E5:3 | r:2 F#5:1 B5:2 | r:5 | r:3.5 E6:1.5 | r:1 Ab5:.5 C6:.5 D6:3 | r:2 C6:1 G5:2");
    s.on(strings).hairpin(0.7, 1.0).line(Strings, 0.42, 0, "E3+Bb3:5 | E3+B3:5 | E3+B3:5 | F#3+B3:5 | A3+E4:5 | B3+E4:5 | G3+C4:5 | F3+C4:5");
    s.on(clock).drum(Rim, 0.30, 0.5, "x....o....").arp(Pizzicato, 0.40, "C3", 1.0, "0 . . 3 .");
    s.on(bass).arp(Bass, 0.44, "G1", 1.0, "0 _ _ . .");

    s.section("mirror", MIRROR_OVER);
    s.on(bed).pad(Glass, 0.34, 2, "G3").arp(Pad, 0.40, "F2", 5.0, "0");
    s.on(reed).line(Chalumeau, 0.58, 0, MIRROR);
    s.on(glass).octave(1).line(Glass, 0.56, 0, MIRROR);
    s.on(under).line(Chalumeau, 0.46, 0, "Ab3:3 F#3:2 | G3:3 Eb3:2 | Bb3:3 Ab3:2 | G3:3 D3:2 | Eb3:3 G3:2 | F3:3 Ab3:2 | G3:2 F3:3 | Eb3:5");
    s.on(strings).line(Strings, 0.44, 0, "D3+C4:5 | Eb3+Bb3:5 | E3+D4:5 | Eb3+Bb3:5 | Eb3+C4:5 | F3+C4:5 | F3+B3:5 | Eb3+C4:5");
    s.on(drops).line(Flageolet, 0.38, 1, "r:3.5 G5:1.5 | r:5 | r:3.5 G5:1.5 | r:5 | r:5 | r:5 | r:2 G5:1 C6:2");
    s.on(clock).drum(Rim, 0.34, 0.5, "x..o.x..o.").arp(Pizzicato, 0.44, "C3", 1.0, "0 . 2 . 3");
    s.on(bass).arp(Bass, 0.46, "F1", 1.0, "0 _ . 2 _");
    s.on(skins).drum(FrameDrum, 0.42, 0.5, "x.....o...|x...t.o...");
    s.on(wheels).arp(Celesta, 0.36, "C5", 0.5, "4 . 2 . 3 1 . 2 . .");

    s.section("clock", "Cm | % | Abmaj7 | % | Fm6 | % | D7b5 | Bb7b5");
    s.on(bed).pad(Glass, 0.34, 2, "G3").arp(Pad, 0.42, "F2", 5.0, "0");
    s.on(drops).line(Flageolet, 0.40, 1, "r:2.5 C6:.5 G5:2 | r:5 | r:2.5 C6:.5 Eb6:2 | r:5 | r:2.5 D6:.5 C6:2 | r:5 | r:2.5 Bb5:.5 D5:2");
    s.on(clock).drum(Rim, 0.38, 0.5, "x.ox.x.ox.|x.oxo.xox.").arp(Pizzicato, 0.48, "C3", 0.5, "0 . 2 3 . 2 . 3 4 . | 0 . 2 3 . 4 . 3 2 .");
    s.on(bass).arp(Bass, 0.48, "F1", 0.5, "0 _ . 0 _ 2 _ . 0 _");
    s.on(skins).drum(FrameDrum, 0.44, 0.5, "x.tx.t.xt.|x.tx.t.xtt");
    s.on(wheels).arp(Celesta, 0.38, "C5", 0.5, "0 . 3 2 . 4 . 2 3 .");
    s.on(strings).hairpin(0.6, 1.05).line(Strings, 0.42, 0, "Eb3:5 | G3:5 | Ab3:5 | C4:5 | C4:5 | D4:5 | C4+F#4:5 | Bb3+E4:5");

    s.section("answer", SOLVE_OVER);
    s.on(bed).pad(Glass, 0.34, 2, "G3").arp(Pad, 0.40, "F2", 5.0, "0");
    s.on(reed).line(Chalumeau, 0.58, 0, SOLVE);
    s.on(glass).octave(1).line(Glass, 0.56, 0, SOLVE);
    s.on(under).line(Chalumeau, 0.44, 0, "r:5 | r:3 G3:2 | r:2 C4:3 | Eb3:5 | r:3 F3:2 | Ab3:3 D3:2 | G3:2 F3:3 | Eb3:5");
    s.on(strings).line(Strings, 0.42, 0, "E3+Bb3:5 | G3+Bb3:5 | F#3+C4:5 | G3+C4:5 | Ab3+C4:5 | F3+C4:5 | F3+B3:5 | Eb3+G3:5");
    s.on(drops).line(Flageolet, 0.40, 1, "r:5 | r:5 | r:3.5 Eb6:1.5 | r:5 | r:5 | r:5 | r:1.5 G5:1 Eb6:.5 C6:2");
    s.on(clock).drum(Rim, 0.34, 0.5, "x..o.x..o.").arp(Pizzicato, 0.44, "C3", 1.0, "0 . 2 . 3");
    s.on(bass).arp(Bass, 0.46, "F1", 1.0, "0 _ . 2 _");
    s.on(skins).drum(FrameDrum, 0.42, 0.5, "x.....o...|x...t.o...");
    s.on(wheels).arp(Celesta, 0.36, "C5", 0.5, "0 . 3 . 4 2 . 3 . .");

    parts::edge(&mut s, "D5 | %", 2, 0.5).line(Tremolo, 0.48, 0, "G5+D6:5 | G5+C6:5").line(Flageolet, 0.44, 0, "D6:.5 C6 D6 C6 D6 C6 D6 C6 D6 C6 | D6:.5 C6 D6 C6 D6 C6 D6 C6 D6 C6");
    parts::heart(&mut s, 0.5, "X.x.......");

    // The clockwork has noticed her.
    parts::hunted(&mut s, "Cm | %", 1, 0.25)
        .line(Pizzicato, 0.60, 0, "C3:.5 C3 G3 C3 F#3 C3 C3 G3 F#3 Eb3 | C3:.5 C3 G3 C3 F#3 C3 C3 Ab3 F#3 D3")
        .octave(-1)
        .line(Piano, 0.50, 0, "C3:1.5 C3:1 C3:1.5 F#3:1 | C3:1.5 C3:1 C3:1.5 Ab3:1");
    parts::drone(&mut s, 2, 0.4).line(BowedMetal, 0.50, 0, "C3+G3:10").line(Strings, 0.44, 0, "C2:10").drum(Taiko, 0.36, 0.5, "x.........");
    parts::chase(&mut s, 2, 0.3)
        .drum(MidDrum, 0.52, 0.5, "x..x.x..x.|x..x.x.xxx")
        .drum(Rim, 0.44, 0.5, ".oo.o.oo.o")
        .drum(Taiko, 0.60, 0.5, "X....x....")
        .line(Chalumeau, 0.80, 0, "C4:1 D4:.5 E4:.5 F#4:3 | G4:2 Eb4:1 C4:2");

    wonder(&mut s);
    parts::ache(&mut s, "Cm | Abmaj7/C | Fm6/C | G7sus4/C", 2, 0.5)
        .pad(Pad, 0.42, 3, "Eb3")
        .arp(Strings, 0.36, "C2", 5.0, "0")
        .line(Chalumeau, 0.60, 0, "r:1 C3:1 D3:1 Eb3:2 | G3:3 Eb3:2 | r:1 F3:1 Ab3:1 G3:2 | F3:3 D3:2");
    s
}

/// Light on the water: fourths and fifths that fit the minor and the whole tones.
fn wonder(s: &mut Piece) {
    let lights = "D6:.5 G6 C7:1.5 r:1 G6:.5 D6:1 | r:1.5 C6:.5 D6 G6:2.5 | G6:.5 D6 C6:1.5 r:1 D6:.5 G6:1 | r:1.5 G6:.5 C7 D7:2.5";
    parts::glow(s, "D5 | % | % | %", 4).line(Celesta, 0.44, 0, lights).octave(-1).line(Flageolet, 0.42, 0, lights);
    parts::voices(s, 4).line(Choir, 0.36, 0, "C4:10 | C4+C5:10");
}

fn temple() -> Piece {
    let mut s = Piece::new(Music::Temple, 58.0, 5, "Cm");
    let still = |l: Layer| parts::calm(l).fade(Peril, 0.8, 0.4);
    let bed = s.layer(parts::calm(Layer::new("bed", -7.0).rest().rate(Low).cell(2).wide(0.6).hall(0.7)).fade(Peril, 1.5, 0.2));
    let glass = s.layer(still(Layer::new("glass", 0.0).rate(Low).cell(4).pan(0.15).hall(0.75)).melody());
    let ask = s.layer(still(Layer::new("ask", 0.0).rate(Low).cell(4).pan(0.15).hall(0.75)).pass(0, 2).melody());
    let deep = s.layer(still(Layer::new("deep", -0.5).rate(Low).cell(4).pan(-0.1).hall(0.65)).pass(1, 2).melody());
    let reed = s.layer(still(Layer::new("reed", -3.0).rate(Low).cell(4).pan(-0.25).hall(0.6)).fade(Motion, 0.20, 0.50).pass(0, 2));
    let drops = s.layer(parts::calm(Layer::new("drops", -8.0).rate(Low).cell(2).pan(0.4).hall(0.85)).fade(Peril, 0.8, 0.4));
    let harp = s.layer(still(Layer::new("harp", -7.0).rate(Low).pan(-0.35).hall(0.55)).fade(Motion, 0.12, 0.45));
    let pulse = s.layer(parts::calm(Layer::new("pulse", -6.0).rate(Low).pan(0.1).hall(0.35)).fade(Motion, 0.30, 0.65));
    let skins = s.layer(still(Layer::new("skins", -7.0).pan(0.1).hall(0.5)).fade(Motion, 0.45, 0.80));
    let choir = s.layer(parts::calm(Layer::new("choir", -7.0).rate(Low).cell(2).wide(0.6).hall(0.7)).fade(Motion, 0.20, 0.60));
    s.also(choir, |l| parts::calm(l).fade(Motion, 0.60, 0.20).fade(Wonder, 0.10, 0.50));

    s.section("open", "Cm9 | % | C7b5 | %");
    s.on(bed).pad(Pad, 0.44, 3, "G3").line(BowedMetal, 0.44, 0, "C3+G3:10 | C3+F#3:10");
    s.on(drops).line(Flageolet, 0.42, 0, "r:2.5 D6:2.5 | r:1 G5:4 | r:2.5 E6:2.5 | r:1 F#5:1.5 C6:2.5");
    s.on(pulse).arp(Bass, 0.42, "C2", 1.0, "0 _ . . .");

    s.section("hall", ASK_OVER);
    s.on(bed).pad(Pad, 0.38, 3, "G3").arp(Strings, 0.34, "F2", 5.0, "0");
    s.on(ask).octave(1).line(Glass, 0.60, 0, ASK);
    s.on(deep).line(Chalumeau, 0.56, 0, ASK);
    // What goes up in the glass comes down here.
    s.on(reed).line(Chalumeau, 0.46, 0, "r:5 | C4:1 Bb3:.5 Ab3:.5 G3:3 | r:5 | D4:1 C4:.5 Ab3:.5 F3:3 | r:5 | Eb4:1 C4:.5 Ab3:.5 G3:3 | r:5 | F4:1 D4:.5 C4:.5 G3:3");
    s.on(drops).line(Flageolet, 0.36, 3, "r:3.5 C6:1.5 | r:5 | r:5 | r:5 | r:2.5 C6:1 G5:1.5");
    s.on(harp).arp(Harp, 0.42, "C3", 0.5, "0 . . 2 . 3 . . 4 .");
    s.on(pulse).arp(Bass, 0.44, "F1", 1.0, "0 _ . 0 .");
    s.on(skins).drum(Taiko, 0.34, 0.5, "x.........").drum(Rim, 0.30, 0.5, ".......o.o|.......o..");
    s.on(choir).pad(Choir, 0.36, 2, "C3");

    s.section("deep", "Abmaj7 | % | Ab7b5 | % | Fm6 | % | D7b5 | Bb7b5");
    s.on(bed).pad(Pad, 0.38, 3, "G3").arp(Strings, 0.38, "D2", 5.0, "0");
    s.on(drops).line(Flageolet, 0.42, 0, "r:1 Eb6:.5 D6:.5 C6:3 | r:5 | r:1 D6:.5 C6:.5 F#5:3 | r:5 | r:1 D6:.5 C6:.5 Ab5:3 | r:5 | r:1 C6:.5 Ab5:.5 F#5:3 | r:3 Ab5:2");
    s.on(reed).line(Chalumeau, 0.48, 1, "r:2 Eb3:1 C3:2 | r:5 | r:2 F#3:1 D3:2 | r:5 | r:2 C3:1 Ab3:2 | r:5 | Ab3:3 D3:2");
    s.on(harp).arp(Harp, 0.40, "C3", 0.5, "0 . 2 . . 3 . 4 . .");
    s.on(pulse).arp(Bass, 0.46, "F1", 1.0, "0 _ 0 . 2");
    s.on(skins).drum(Taiko, 0.36, 0.5, "x....o....").drum(Rim, 0.30, 0.5, "..o...o..o");
    s.on(choir).hairpin(0.8, 1.1).pad(Choir, 0.38, 2, "C3");

    // Roots and water: for once the E stays what it was in the question.
    s.section("roots", "Cadd9 | G/B | Am7 | Cmaj7/G | Fmaj7 | Cadd9/E | Abmaj7 | G7sus4");
    s.on(bed).hairpin(0.9, 1.1).pad(Pad, 0.40, 3, "G3").arp(Strings, 0.36, "E2", 5.0, "0");
    s.on(glass).octave(1).line(
        Glass,
        0.62,
        0,
        "C4:1 D4:.5 E4:.5 G4:3 | B4:2 G4:1 D4:2 | C4:1 D4:.5 E4:.5 A4:3 | G4:2 E4:1 B3:2 | A3:1 C4:.5 E4:.5 A4:3 | G4:2 E4:1 D4:2 | C4:1 D4:.5 Eb4:.5 G4:3 | F4:2 D4:3",
    );
    s.on(reed).line(Chalumeau, 0.46, 0, "r:5 | r:2 D4:1 B3:2 | r:5 | r:2 B3:1 G3:2 | r:5 | r:2 C4:1 G3:2 | r:5 | r:2 C4:1 G3:2");
    s.on(harp).arp(Harp, 0.44, "C3", 0.5, "0 2 3 . 4 . 5 . 4 3");
    s.on(pulse).arp(Bass, 0.46, "E1", 1.0, "0 _ . 2 .");
    s.on(skins).drum(Taiko, 0.34, 0.5, "x.....o...").drum(FrameDrum, 0.34, 0.5, "...t....t.");
    s.on(choir).pad(Choir, 0.38, 2, "G3");

    s.section("rest", "Cm9 | % | C7b5 | G7sus4");
    s.on(bed).hairpin(1.0, 0.85).pad(Pad, 0.44, 3, "G3").line(BowedMetal, 0.44, 0, "C3+G3:10");
    s.on(deep).line(Chalumeau, 0.44, 0, "r:5 | r:5 | C4:1 D4:.5 E4:.5 F#4:3 | r:5");
    s.on(drops).line(Flageolet, 0.40, 0, "r:2.5 Eb6:2.5 | r:5 | r:5 | r:2.5 D6:2.5");
    s.on(pulse).arp(Bass, 0.42, "C2", 1.0, "0 _ . . .");

    parts::edge(&mut s, "D5 | %", 2, 0.6).line(Tremolo, 0.48, 0, "G5+D6:5 | G5+C6:5");
    parts::heart(&mut s, 0.5, "X.x.......");
    parts::hunted(&mut s, "Cm | %", 1, 0.35)
        .line(Pizzicato, 0.58, 0, "C3:.25 C3 C3:.5 G3 C3 F#3:.5 C3:.25 C3 C3:.5 G3 F#3 Eb3 | C3:.25 C3 C3:.5 G3 C3 F#3:.5 C3:.25 C3 C3:.5 Ab3 F#3 D3")
        .line(Piano, 0.48, 0, "C2:1.5 C2:1 C2:1.5 F#2:1 | C2:1.5 C2:1 C2:1.5 Ab2:1");
    parts::drone(&mut s, 2, 0.5).line(BowedMetal, 0.50, 0, "C3+G3:10").line(Strings, 0.44, 0, "C2:10").drum(Taiko, 0.36, 0.5, "x....o....");
    parts::chase(&mut s, 2, 0.4)
        .drum(MidDrum, 0.52, 0.25, "x.xx..x.x.x..xx..x..")
        .drum(Rim, 0.44, 0.25, ".o.o.oo.o.o.oo.o.ooo")
        .drum(Taiko, 0.60, 0.5, "X..x.X..x.")
        .line(Chalumeau, 0.80, 0, "C4:1 D4:.5 E4:.5 F#4:3 | G4:2 Eb4:1 C4:2");
    wonder(&mut s);
    parts::ache(&mut s, "Cm | Abmaj7/C | Fm6/C | G7sus4/C", 2, 0.6)
        .pad(Pad, 0.42, 3, "Eb3")
        .arp(Strings, 0.36, "C2", 5.0, "0")
        .line(Chalumeau, 0.60, 0, "r:1 C3:1 D3:1 Eb3:2 | G3:3 Eb3:2 | r:1 F3:1 Ab3:1 G3:2 | F3:3 D3:2");
    s
}

fn combat() -> Piece {
    let mut s = Piece::new(Music::Combat, 138.0, 5, "Cm");
    s.loops = vec![(4, 44)];
    let gears = s.layer(Layer::new("gears", -5.0).pan(-0.25).hall(0.2));
    let bass = s.layer(Layer::new("bass", -5.5).rate(Low).hall(0.1));
    let taiko = s.layer(Layer::new("taiko", -3.5).hall(0.2).fade(Danger, -0.4, 0.30));
    let mids = s.layer(Layer::new("mids", -5.0).pan(-0.1).hall(0.2).fade(Danger, 0.10, 0.40).fade(Wounded, 1.3, 0.6));
    let tick = s.layer(Layer::new("tick", -9.0).rate(High).pan(0.3).hall(0.15).fade(Danger, 0.30, 0.60).fade(Wounded, 1.2, 0.5));
    let air = s.layer(Layer::new("air", -9.0).rate(High).pan(0.15).hall(0.25).fade(Danger, 0.05, 0.40));
    let hammer = s.layer(Layer::new("hammer", 0.0).cell(2).pan(0.1).hall(0.3).fade(Danger, -0.3, 0.30).fade(Wounded, 1.2, 0.5).melody());
    let horns = s.layer(Layer::new("horns", -2.5).cell(2).pan(0.25).hall(0.35).fade(Danger, 0.35, 0.65).fade(Wounded, 1.1, 0.5));
    let strings = s.layer(Layer::new("strings", -3.5).cell(2).pan(-0.25).wide(0.5).hall(0.35).fade(Danger, 0.15, 0.50).fade(Wounded, 1.2, 0.5));
    let chords = s.layer(Layer::new("chords", -8.0).rate(Low).wide(0.8).hall(0.4).fade(Danger, -0.4, 0.3));
    let choir = s.layer(Layer::new("choir", -5.5).rate(Low).cell(2).wide(0.8).hall(0.5).fade(Danger, 0.60, 0.90));
    let stabs = s.layer(Layer::new("stabs", -4.0).pan(0.1).hall(0.3).fade(Danger, 0.70, 0.95));

    let kit = |s: &mut Piece| {
        s.on(gears).arp(Spiccato, 0.64, "C3", 0.5, "0! 0 2 0! 3 0! 0 2 4! 3");
        s.on(bass).arp(Bass, 0.72, "F1", 0.5, "0! . 0 0! . 0! . 0 0! .");
        s.on(taiko).drum(Taiko, 0.92, 0.5, "X..X.X..X.|X..X.X.xX.");
        s.on(mids).drum(MidDrum, 0.56, 0.25, "....x...x.....x.x.xx");
        s.on(tick).drum(Rim, 0.46, 0.5, "x.ox.x.ox.").drum(Shaker, 0.34, 0.25, "x.o.o.x.o.x.o.o.x.o.");
        s.on(chords).pad(Strings, 0.38, 3, "G3");
    };
    s.section("call", "Cm | % | C7b5 | G7#5");
    kit(&mut s);
    s.on(air).hit(Cymbal, 0.60, 0.0);
    s.on(stabs).line(Brass, 0.70, 0, "C3+G3+Eb4:.5 r:4 C3+G3:.5 | r:5 | C3+F#3+E4:.5 r:4 C3+F#3:.5 | G2+F3+B3:.5 r:2 G3+B3:.5 r:1 G3+D#4:1");

    // Both hands of the piano, an octave apart.
    let hands = |s: &mut Piece, tune: &str| {
        s.on(hammer).line(Piano, 0.84, 0, tune).octave(1).line(Piano, 0.80, 0, tune);
    };
    s.section("riddle", ASK_OVER);
    kit(&mut s);
    hands(&mut s, ASK);
    s.on(strings).line(
        Strings,
        0.66,
        0,
        "r:3 C5:.5 Bb4:.5 Ab4:.5 F#4:.5 | r:5 | r:3 Bb4:.5 Ab4:.5 F#4:.5 E4:.5 | r:5 | r:5 | r:2 Eb5:1 D5:1 C5:1 | r:3 Eb5:1 C5:1 | D5:1 C5:.5 D5:.5 F5:3",
    );
    s.on(stabs).line(
        Brass,
        0.68,
        0,
        "r:5 | C3+G3+Eb4:.5 r:4.5 | r:5 | F3+Ab3+D4:.5 r:4.5 | r:5 | Ab2+Eb3+C4:.5 r:2 Ab2+Eb3+C4:.5 r:2 | G2+Eb3+C4:.5 r:4.5 | G2+F3+C4:1 r:1.5 G2+F3+C4:.5 r:1 G2+F3+B3:1",
    );

    s.section("answer", SOLVE_OVER);
    kit(&mut s);
    hands(&mut s, SOLVE);
    s.on(horns).line(Horn, 0.84, 0, SOLVE);
    s.on(strings).line(
        Strings,
        0.68,
        0,
        "r:5 | r:3 Bb5:1 G5:1 | F#5:3 Ab5:.5 Bb5:.5 C6:1 | G5:5 | Ab5:3 G5:1 F5:1 | F5:3 D5:1 C5:1 | B4:2 D#5:1 G5:2 | C5:1 D5:.5 E5:.5 F#5:1 G5:2",
    );
    s.on(stabs).line(
        Brass,
        0.70,
        0,
        "r:5 | Eb3+G3+Bb3:.5 r:4.5 | r:5 | C3+G3+Eb4:.5 r:4.5 | F3+Ab3+C4:.5 r:2 F3+Ab3+C4:.5 r:2 | D3+Ab3+C4:.5 r:4.5 | G2+F3+B3:2 D3+G3+B3:1 G3+B3+D#4:2 | C3+G3+Eb4:1.5 r:3.5",
    );
    s.on(air).swell_out(0.5);

    // Nobody sings: only the wheels, and something that climbs in whole tones.
    s.section("clock", "Cm | % | Abmaj7 | % | Fm6 | % | D7b5 | G7#5");
    s.on(gears).hairpin(0.85, 1.1).arp(Spiccato, 0.62, "C3", 0.25, "0! . 0 2 . 0 3! . 2 . 0! . 0 2 . 0 4! . 3 2");
    s.on(bass).arp(Bass, 0.72, "F1", 0.5, "0! . . 0! . 0! . . 0! 0");
    s.on(taiko).drum(Taiko, 0.88, 0.5, "X....X....|X....X..xx");
    s.on(mids).hairpin(0.7, 1.1).drum(MidDrum, 0.54, 0.25, "x..x..x...x..x..x.x.");
    s.on(tick).hairpin(0.7, 1.1).drum(Rim, 0.46, 0.25, "x.o.x.o.x.x.o.x.o.x.").drum(HighDrum, 0.34, 0.25, "..x...x....x...x..xx");
    s.on(chords).pad(Strings, 0.40, 3, "G3");
    s.on(hammer).line(Piano, 0.76, 0, "C3+C4:.5 r:2 C3+C4:.5 r:2 | r:5 | Ab2+Ab3:.5 r:2 Ab2+Ab3:.5 r:2 | r:5 | F2+F3:.5 r:2 F2+F3:.5 r:2 | r:5 | D3+D4:.5 r:1 F#3+F#4:.5 r:.5 C4+C5:2.5 | D#4+D#5:1 B3+B4:1 G3+G4:3");
    s.on(strings).hairpin(0.6, 1.1).line(Strings, 0.66, 0, "G4:5 | Eb5:3 D5:2 | C5:5 | G5:3 Eb5:2 | D5:5 | Ab5:3 F5:2 | C5:1 D5:1 E5:1 F#5:1 Ab5:1 | B5:3 D#6:2");
    s.on(air).hit(Cymbal, 0.44, 0.0).swell_out(0.6);

    s.section("mirror", MIRROR_OVER);
    kit(&mut s);
    hands(&mut s, MIRROR);
    s.on(horns).line(Horn, 0.78, 0, "Ab3:2 C4:1 D4:2 | Eb4:3 C4:2 | Ab3:2 D4:1 E4:2 | Eb4:3 D4:2 | C4:2 Eb4:1 G4:2 | F4:3 Eb4:2 | F4:2 D4:1 B3:2 | C4:5");
    s.on(strings).octave(1).line(Strings, 0.66, 0, "r:5 | r:2 Eb5:1 C5:2 | r:5 | r:2 D5:1 Eb5:2 | r:2 C5:1 D5:1 Eb5:1 | C5:3 Ab4:2 | F4:2 Ab4:1 D5:2 | Eb5:2 C5:3");
    s.on(air).hit(Cymbal, 0.58, 0.0);
    s.on(choir).pad(Choir, 0.48, 3, "G3");

    // The first bars of the solution from the temple, over everything.
    s.section("roots", "Cadd9 | G/B | Am7 | Em/G | Fmaj7 | Cadd9/E | Abmaj7 | G7#5");
    s.on(gears).arp(Spiccato, 0.62, "C3", 0.5, "0! 2 3 2! 4 0! 2 3 4! 3");
    s.on(bass).arp(Bass, 0.72, "E1", 0.5, "0! . 0 0! . 0! . 0 0! .");
    s.on(taiko).drum(Taiko, 0.92, 0.5, "X..X.X..X.|X..X.X.xxx");
    s.on(mids).drum(MidDrum, 0.56, 0.25, "....x...x.....x.x.xx");
    s.on(tick).drum(Rim, 0.46, 0.5, "x.ox.x.ox.").drum(Shaker, 0.34, 0.25, "x.o.o.x.o.x.o.o.x.o.");
    s.on(chords).pad(Strings, 0.38, 3, "G3");
    let open = "C4:1 D4:.5 E4:.5 G4:3 | B4:2 G4:1 D4:2 | C4:1 D4:.5 E4:.5 A4:3 | G4:2 E4:1 B3:2 | A3:1 C4:.5 E4:.5 A4:3 | C5:2 G4:1 E4:2 | Eb4:1 G4:.5 C5:.5 Eb5:3 | D#5:2 B4:1 G4:2";
    hands(&mut s, open);
    s.on(horns).line(Horn, 0.84, 0, open);
    s.on(strings).octave(1).line(Strings, 0.72, 0, "E4:3 G4:2 | D5:5 | C5:3 A4:2 | B4:5 | C5:3 A4:2 | E5:5 | Eb5:3 C5:2 | B4:3 G4:2");
    s.on(choir).pad(Choir, 0.52, 4, "G3");
    s.on(stabs).line(
        Brass,
        0.66,
        0,
        "C3+G3+E4:3 r:2 | B2+G3+D4:3 r:2 | A2+G3+C4:3 r:2 | G2+E3+B3:3 r:2 | F3+A3+C4:3 r:2 | E3+G3+C4:3 r:2 | Ab2+Eb3+C4:3 r:2 | G2+F3+B3:1.5 r:1 G2+F3+B3:1.5 r:1",
    );
    s.on(air).hit(Cymbal, 0.60, 0.0).swell_out(0.5);

    parts::fight::edge(&mut s, "D5 | %", 2, 0.5).line(Tremolo, 0.50, 0, "G5+D6:10");
    parts::fight::heart(&mut s, 0.5, "X.x.......");
    parts::fight::ache(&mut s, "Cm | % | % | %", 4, 0.6).line(Choir, 0.50, 0, "C3+G3:20").line(Strings, 0.44, 0, "C2:20");
    s
}
