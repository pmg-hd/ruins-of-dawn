//! The mountain pass, in snow and wind: somebody calls across the valley, and the mountain answers.
//!
//! - Explore (A dorian, 9/8): a fiddle calls up a fifth and a horn on the other side gives the call back. The second time round the far side
//!   begins, the third time voices hum it. On the ridge every call starts from a higher ledge, and at last both sing together.
//! - Temple (A minor, 9/8): the same call as a chant of low voices between thawing bells; with the thaw its third turns major.
//! - Combat (A minor, 9/8 as 2+2+2+3): one bar is half a bar of Explore, so the hunters there already beat its drums.
use super::Suite;
use crate::{
    music::{
        bank::{Axis::*, Rate::*},
        compose::{
            band::Inst::*,
            parts,
            score::{Layer, Piece, Scale},
        },
    },
    types::Music,
};

/// The call, its answer, and what the mountain gives back: degrees of A dorian.
const CALL: &str = "1:2 2:1 5:6 | 7:2 6:1 4:3 5:3 | 8:2 7:1 5:3 6:3 | 2:6 r:3 | 1:2 2:1 5:6 | 7:2 8:1 9:3 6:3 | 10:2 9:1 8:3 6:3 | 4:2 2:1 1:5 r:1";
const ANSWER: &str = "5:2 7:1 10:6 | 9:2 8:1 7:3 4:3 | 5:2 6:1 8:3 7:3 | 5:2 4:1 2:4 r:2 | 5:2 7:1 10:2 11:1 12:3 | 11:2 9:1 7:3 9:3 | 8:2 6:1 4:3 6:3 | 5:6 r:3";
const ECHO: &str = "r:6 1:2 2:1 | 5:6 r:3 | r:9 | r:6 5:2 4:1 | 3:6 1:2 2:1 | 5:6 4:3 | r:9 | r:6 3:2 2:1";
const CALL_CHORDS: &str = "Am7 | G6 | Am7 Am7 D | Em7 | Am7/C | G6 G6 D/F# | Am7/C Am7 D | Em7 Am Am";
const ANSWER_CHORDS: &str = "Cmaj7 | G/B | Am7 | Em7 | Cmaj7 | G/B | D | Em7";

/// The same bar or phrase as often as needed.
fn again(line: &str, times: usize) -> String {
    vec![line; times].join(" | ")
}

pub fn suite() -> Suite {
    Suite::new([explore(), temple(), combat()])
}

fn explore() -> Piece {
    let (high, low) = (Scale::new("A4", "dorian"), Scale::new("A3", "dorian"));
    let mut s = Piece::new(Music::Explore, 152.0, 9, "Am");
    s.entries = vec![0, 8, 24];
    let bed = s.layer(parts::calm(Layer::new("bed", -8.0).rest().rate(Low).cell(2).wide(0.8).hall(0.5)).fade(Peril, 1.5, 0.2));
    let bells = s.layer(parts::calm(Layer::new("bells", -11.0).rest().rate(Low).cell(4).pan(0.35).hall(0.8)));
    let fiddle = s.layer(parts::calm(Layer::new("fiddle", 0.0).cell(4).pan(-0.12).hall(0.5)).fade(Peril, 0.7, 0.3).pass(0, 3).melody());
    let horn = s.layer(parts::calm(Layer::new("horn", 0.0).rate(Low).cell(4).pan(0.15).hall(0.6)).fade(Peril, 0.7, 0.3).pass(1, 3).melody());
    let hum = s.layer(parts::calm(Layer::new("hum", -1.0).rate(Low).cell(4).wide(0.5).hall(0.6)).fade(Motion, 0.10, 0.40).fade(Peril, 0.7, 0.3).pass(2, 3).melody());
    let far = s.layer(parts::calm(Layer::new("far", -9.0).rate(Low).cell(4).pan(0.55).hall(0.95)).fade(Peril, 0.7, 0.3));
    let strings = s.layer(parts::calm(Layer::new("strings", 0.0).cell(4).pan(-0.1).wide(0.5).hall(0.5)).fade(Motion, 0.20, 0.50).fade(Peril, 0.7, 0.3).melody());
    let inner = s.layer(parts::calm(Layer::new("inner", -8.0).rate(Low).cell(4).pan(0.2).wide(0.4).hall(0.5)).fade(Motion, 0.30, 0.60).fade(Peril, 0.7, 0.3));
    let frost = s.layer(parts::calm(Layer::new("frost", -10.0).rate(Low).cell(2).pan(0.4).hall(0.6)).fade(Motion, 0.05, 0.35));
    let twang = s.layer(parts::calm(Layer::new("twang", -9.0).rate(Low).cell(2).pan(-0.3).hall(0.2)).fade(Motion, 0.15, 0.50).fade(Peril, 0.7, 0.3));
    let bass = s.layer(parts::calm(Layer::new("bass", -7.0).rate(Low).hall(0.15)).fade(Motion, 0.20, 0.55));
    let skins = s.layer(parts::calm(Layer::new("skins", -7.0).cell(2).hall(0.3)).fade(Motion, 0.35, 0.70).fade(Peril, 0.6, 0.2));
    let harness = s.layer(parts::calm(Layer::new("harness", -15.0).rate(High).cell(2).pan(0.3).hall(0.2)).fade(Motion, 0.50, 0.85).fade(Peril, 0.6, 0.2));
    let run = s.layer(parts::calm(Layer::new("run", -9.0).pan(0.2).hall(0.3)).fade(Motion, 0.70, 1.0).fade(Peril, 0.6, 0.2));

    let walk = "0 . . 0 . 2 0 . .";
    let step = "X..o.tx.t | X..o.tx.o";
    let trot = "0 2 3 2 3 2 0 3 2";
    let ride = "A2:1.5 r:.5 A2:1 A2:1.5 r:.5 A2:1 A2:1 A2:1 A2:1 | A2:1.5 r:.5 A2:1 A2:1.5 r:1.5 A2:1.5 r:.5 A2:1";

    s.section("valley", "Am7 | % | G6/A | % | Am7 | % | Em7/A | %");
    s.on(bed).pad(Strings, 0.34, 2, "E3").arp(Strings, 0.30, "E2", 9.0, "0");
    s.on(bells).line(TubularBell, 0.45, 0, "E4:9 | r:9 | r:9 | r:6 B4:3 | E4:9 | r:9 | r:9 | r:9");
    s.on(far).line(Horn, 0.60, 1, "r:3 A3:2 B3:1 E4:3 | E4:3 r:6").line(Horn, 0.52, 5, "r:3 A3:2 B3:1 E4:3 | D4:2 B3:1 B3:6");
    s.on(frost).line(Flageolet, 0.45, 0, &again("r:4 E6:1 A5:4 | r:7 G5:2 | r:9 | r:3 D6:1 B5:5", 2));
    s.on(twang).line(JawHarp, 0.50, 0, &again(ride, 4));
    s.on(bass).arp(Bass, 0.42, "E2", 1.0, "0 . . . . . 0 . .");
    s.on(skins).drum(BigFrame, 0.50, 1.0, "X.....o.t | X..o.....").drum(FrameDrum, 0.30, 1.0, ".....t... | ........t");
    s.on(harness).drum(Shaker, 0.30, 1.0, "o.ox.oo.o");
    s.on(run).arp(Spiccato, 0.40, "E3", 1.0, trot);

    s.section("call", CALL_CHORDS);
    s.on(bed).pad(Strings, 0.34, 2, "E3").arp(Strings, 0.30, "E2", 3.0, "0 _ _");
    s.on(fiddle).line(Fiddle, 0.68, 0, &high.sing(CALL));
    s.on(horn).line(Horn, 0.72, 0, &low.sing(CALL));
    s.on(hum).line(Choir, 0.60, 0, &low.sing(CALL));
    s.on(far).line(Horn, 0.56, 0, &low.sing(ECHO));
    s.on(bells).line(TubularBell, 0.45, 0, "r:9 | r:9 | r:9 | r:3 B4:6 | r:9 | r:9 | r:9 | r:9");
    s.on(twang).line(JawHarp, 0.50, 0, &again(ride, 4));
    s.on(bass).arp(Bass, 0.46, "E2", 1.0, walk);
    s.on(skins).drum(BigFrame, 0.56, 1.0, step).drum(FrameDrum, 0.34, 1.0, "...o.tx.t | ...o.tx.o");
    s.on(harness).drum(Shaker, 0.34, 1.0, "x.ox.oxoo");
    s.on(run).arp(Spiccato, 0.42, "E3", 1.0, trot);

    s.section("answer", ANSWER_CHORDS);
    s.on(bed).pad(Strings, 0.34, 2, "E3").arp(Strings, 0.30, "E2", 9.0, "0");
    s.on(fiddle).line(Fiddle, 0.72, 0, &high.sing(ANSWER));
    s.on(horn).line(Horn, 0.74, 0, &low.sing(ANSWER));
    s.on(inner).line(Strings, 0.44, 0, "G4:9 | D4:6 G4:3 | C4:6 E4:3 | D4:6 B3:3 | C4:6 E4:3 | G4:6 D4:3 | F#4:6 D4:3 | B3:9");
    s.on(far).line(Horn, 0.50, 3, "r:6 A3:2 B3:1 | E4:9").line(Horn, 0.50, 7, "r:3 D4:2 B3:1 E4:3");
    s.on(twang).line(JawHarp, 0.46, 0, &again(ride, 4));
    s.on(bass).arp(Bass, 0.48, "E2", 1.0, walk);
    s.on(skins).drum(BigFrame, 0.56, 1.0, step).drum(FrameDrum, 0.34, 1.0, "...o.tx.t | ...o.tx.o");
    s.on(harness).drum(Shaker, 0.34, 1.0, "x.ox.oxoo");
    s.on(run).arp(Spiccato, 0.42, "E3", 1.0, trot);

    s.section("wind", "Am7 | % | G6/A | % | Am7 | % | Em7/A | %");
    s.on(bed).hairpin(0.8, 0.6).pad(Strings, 0.34, 2, "E3").arp(Strings, 0.30, "E2", 9.0, "0");
    s.on(bells).line(TubularBell, 0.45, 0, "E4:9 | r:9 | r:9 | r:6 B4:3 | E4:9 | r:9 | r:9 | r:9");
    s.on(frost).line(Flageolet, 0.45, 0, &again("r:4 E6:1 A5:4 | r:7 G5:2 | r:9 | r:3 D6:1 B5:5", 2));
    s.on(twang).hairpin(1.1, 1.5).line(JawHarp, 0.64, 0, &again("A2:2 A2:1 A2:1 A2:1 A2:1 A2:3 | A2:1 A2:1 A2:1 A2:2 A2:1 A2:3", 4));
    s.on(skins).drum(BigFrame, 0.50, 1.0, "X.....o.t | X..o.....").drum(FrameDrum, 0.30, 1.0, ".....t... | ........t");
    s.on(harness).drum(Shaker, 0.30, 1.0, "o.ox.oo.o");

    let ledges = "C5:2 D5:1 G5:6 | F5:2 D5:1 Bb4:3 D5:3 | Eb5:2 F5:1 Bb5:6 | A5:2 G5:1 F5:3 C5:3
        | G5:2 A5:1 D6:6 | C6:2 Bb5:1 G5:3 E5:3 | A5:2 C6:1 D6:3 F6:3 | E6:2 D6:1 C6:3 G5:3
        | F#5:2 A5:1 D6:6 | B5:2 A5:1 G5:3 B5:3 | A5:2 F#5:1 D5:3 F#5:3 | E5:6 r:3";
    s.section("ridge", "Cm9 | Bbmaj7/D | Ebmaj7#11 | F | Gm9 | C | Bbmaj7 | C | D | G/B | D/A | Em7");
    s.on(strings).hairpin(0.8, 1.1).line(Strings, 0.76, 0, ledges);
    s.on(fiddle).line(Fiddle, 0.60, 0, ledges);
    s.on(horn).octave(-1).line(Horn, 0.60, 0, ledges);
    s.on(inner).hairpin(0.8, 1.1).line(
        Horn,
        0.50,
        0,
        "G3:6 Bb3:3 | Bb3:6 F3:3 | G3:6 Bb3:3 | C4:6 A3:3 | Bb3:6 D4:3 | E4:6 C4:3 | D4:6 Bb3:3 | C4:6 E4:3 | D4:6 F#4:3 | G4:6 D4:3 | F#4:6 D4:3 | B3:9",
    );
    s.on(bed).line(Strings, 0.32, 0, "Eb3+Bb3:9 | F3+Bb3:9 | G3+Bb3:9 | F3+A3:9 | F3+Bb3:9 | E3+G3:9 | F3+Bb3:9 | E3+G3:9 | F#3+A3:9 | G3+B3:9 | F#3+A3:9 | E3+G3:9").arp(Strings, 0.30, "E2", 9.0, "0");
    s.on(bass).arp(Bass, 0.52, "E2", 1.0, "0 . . 0 . 0 2 . 0");
    s.on(skins).drum(BigFrame, 0.62, 1.0, "X..x.tx.t | X..x.tx.x").drum(FrameDrum, 0.38, 1.0, "..tx.tx.t | ..tx.tx.x");
    s.on(harness).drum(Shaker, 0.36, 1.0, "x.ox.oxoo");
    s.on(run).arp(Spiccato, 0.44, "D3", 1.0, trot);

    s.section("together", CALL_CHORDS);
    s.on(bed).pad(Strings, 0.34, 2, "E3").arp(Strings, 0.30, "E2", 3.0, "0 _ _");
    s.on(fiddle).line(Fiddle, 0.72, 0, &high.sing("1:2 2:1 5:6 | 7:2 6:1 4:2 5:1 5:3 | 8:2 7:1 5:2 6:1 6:3 | 2:6 r:3 | 1:2 2:1 5:2 6:1 5:3 | 7:2 8:1 9:3 6:3 | 10:2 9:1 8:3 6:3 | 4:2 2:1 1:6"));
    s.on(horn).line(Horn, 0.72, 0, &low.sing(CALL));
    s.on(hum).line(Choir, 0.60, 0, &low.sing(CALL));
    s.on(inner).line(Strings, 0.46, 0, "E4:9 | D4:6 E4:3 | E4:6 F#4:3 | G4:6 D4:3 | C4:9 | D4:6 F#4:3 | E4:6 F#4:3 | D4:3 C4:6");
    s.on(far).line(Horn, 0.56, 0, &low.sing(ECHO));
    s.on(bells).line(TubularBell, 0.45, 0, "r:9 | r:9 | r:9 | r:3 B4:6 | r:9 | r:9 | r:9 | r:9");
    s.on(twang).line(JawHarp, 0.50, 0, &again(ride, 4));
    s.on(bass).arp(Bass, 0.46, "E2", 1.0, walk);
    s.on(skins).drum(BigFrame, 0.56, 1.0, step).drum(FrameDrum, 0.34, 1.0, "...o.tx.t | ...o.tx.o");
    s.on(harness).drum(Shaker, 0.34, 1.0, "x.ox.oxoo");
    s.on(run).arp(Spiccato, 0.42, "E3", 1.0, trot);

    parts::edge(&mut s, "Dsus4 | %", 2, 0.6).line(Tremolo, 0.48, 0, "D6+A6:9 | D6+G6:9");
    parts::heart(&mut s, 0.5, "X.x......X.x......");
    // Half a bar here is a bar of the fight.
    parts::hunted(&mut s, "Am | %", 2, 0.3).line(
        Spiccato,
        0.56,
        0,
        "A2:1 A2:1 C3:1 A2:.5 A2:.5 G2:.5 A2:1 A2:1 D3:1 C3:.5 A2:.5 G2:.5 | A2:1 A2:1 C3:1 A2:.5 A2:.5 G2:.5 A2:1 E3:1 D3:1 C3:.5 B2:.5 G2:.5",
    );
    parts::drone(&mut s, 2, 0.4).line(Strings, 0.50, 0, "A1+E2:18").line(BigFrame, 0.50, 0, "C4:3 C4:1.5 C4:4.5 | C4:3 C4:1.5 C#4:1.5 C4:3");
    parts::chase(&mut s, 2, 0.3)
        .drum(BigFrame, 0.66, 0.5, "X...x.X..X..xx.X.x")
        .drum(MidDrum, 0.50, 0.5, "..x...x.x..x...x.x")
        .drum(HighDrum, 0.36, 0.5, "x.o.x.o.ox.o.x.oxo")
        .line(Horn, 0.60, 0, "A3:1 B3:1 E4:2.5 r:4.5 | A3:1 B3:1 E4:2.5 D4:1 B3:1 C4:2.5");

    parts::glow(&mut s, "Dsus4 | % | % | %", 4)
        .line(Chime, 0.44, 0, "D6:2 G6:1 D7:6 | r:3 A6:2 G6:1 D6:3 | D6:2 A6:1 G6:6 | r:6 D7:3")
        .octave(-1)
        .line(Flageolet, 0.40, 0, "r:3 D6:2 G6:1 D7:3 | r:9 | r:3 D6:2 A6:1 G6:3 | r:9");
    parts::voices(&mut s, 2).line(Choir, 0.36, 0, "A3+D4+A4:18 | D4+A4+D5:18");
    parts::ache(&mut s, "Am | % | Fmaj7/A | % | Dm6/A | % | E7sus4 | %", 4, 0.6)
        .line(Strings, 0.40, 0, "A2+E3:18 | A2+F3:18 | A2+F3:18 | E2+B2:18")
        .line(Fiddle, 0.56, 0, "A3:2 B3:1 C4:6 | E4:2 C4:1 B3:6 | A3:2 C4:1 F4:6 | E4:2 C4:1 A3:6 | r:3 D4:2 F4:1 E4:3 | D4:6 B3:3 | B3:9 | r:9");
    s
}

fn temple() -> Piece {
    let (voice, above) = (Scale::new("A3", "dorian"), Scale::new("A4", "dorian"));
    let sun = Scale::new("A3", "mixolydian");
    let chant = "1:3 2:3 5:3 | 5:6 r:3 | 7:3 6:3 4:3 | 5:6 r:3 | 8:3 7:3 5:3 | 6:6 5:3 | 4:3 2:3 3:3 | 1:6 r:3";
    let mut s = Piece::new(Music::Temple, 126.0, 9, "Am");
    let bed = s.layer(parts::calm(Layer::new("bed", -7.0).rest().rate(Low).cell(2).wide(0.7).hall(0.6)).fade(Peril, 1.5, 0.2));
    let bowls = s.layer(parts::calm(Layer::new("bowls", -7.0).rest().rate(Low).cell(4).pan(-0.3).hall(0.8)));
    let choir = s.layer(parts::calm(Layer::new("chant", 0.0).rate(Low).cell(4).wide(0.3).hall(0.65)).fade(Peril, 0.8, 0.4).pass(0, 2).melody());
    let fiddle = s.layer(parts::calm(Layer::new("fiddle", 0.0).rate(Low).cell(4).pan(0.15).hall(0.7)).fade(Peril, 0.8, 0.4).pass(1, 2).melody());
    let drops = s.layer(parts::calm(Layer::new("drops", -8.0).cell(4).pan(0.35).hall(0.7)).fade(Motion, 0.05, 0.40));
    let high = s.layer(parts::calm(Layer::new("descant", -7.0).rate(Low).cell(4).wide(0.7).hall(0.7)).fade(Motion, 0.20, 0.60));
    let pulse = s.layer(parts::calm(Layer::new("pulse", -7.0).rate(Low).pan(-0.15).hall(0.4)).fade(Motion, 0.30, 0.65));
    let skins = s.layer(parts::calm(Layer::new("skins", -8.0).cell(2).hall(0.5)).fade(Motion, 0.45, 0.80).fade(Peril, 0.7, 0.3));
    let horn = s.layer(parts::calm(Layer::new("horn", -6.0).rate(Low).cell(4).pan(0.3).hall(0.6)).fade(Motion, 0.45, 0.80));

    let dripping = "E6:4 B5:5 | r:5 D6:1 A5:3 | r:2 B5:7 | r:7 E6:2";
    s.section("ice", "Am7 | % | Em7 | %");
    s.on(bed).line(BowedMetal, 0.50, 0, "A3+E4:18 | B3+E4:18").arp(Strings, 0.34, "E2", 9.0, "0");
    s.on(bowls).line(Bell, 0.50, 0, "A3:9 | r:9 | r:3 E4:6 | r:9");
    s.on(drops).line(Flageolet, 0.45, 0, dripping);
    s.on(pulse).arp(Pizzicato, 0.40, "E2", 1.0, "0 . . . . . 2 . .");
    s.on(skins).drum(BigFrame, 0.40, 1.0, "X........ | ......o..");

    s.section("chant", "Am7 | Em7 | G6 | Em7 | Am7 | D | G6 G6 Am7/C | Am");
    s.on(bed).pad(Strings, 0.36, 2, "E3").arp(Strings, 0.34, "E2", 3.0, "0 _ _");
    s.on(choir).line(Choir, 0.66, 0, &voice.sing(chant));
    s.on(fiddle).line(Fiddle, 0.56, 0, &voice.sing(chant));
    s.on(bowls).line(Bell, 0.44, 0, "r:9 | r:6 E4:3 | r:9 | r:6 B4:3 | r:9 | r:9 | r:9 | r:3 A4:3 E4:3");
    s.on(drops).line(Flageolet, 0.42, 0, "r:9 | r:5 E6:1 D6:3 | r:9 | r:4 B5:5 | r:9 | r:9 | r:9 | r:4 E6:1 A5:4");
    s.on(high).line(Choir, 0.40, 0, "E4:9 | G4:9 | D4:6 G4:3 | G4:9 | C5:6 A4:3 | A4:6 F#4:3 | D4:6 E4:3 | E4:9");
    s.on(pulse).arp(Pizzicato, 0.42, "E2", 1.0, "0 . . 2 . . 3 . .");
    s.on(skins).drum(BigFrame, 0.44, 1.0, "X.....o.. | X..o....t");

    s.section("drops", "Fmaj7 | % | Em7 | % | Fmaj7 | % | G6 | Em7");
    s.on(bed).line(BowedMetal, 0.50, 0, "A3+E4:18 | B3+E4:18 | A3+E4:18 | B3+E4:18").arp(Strings, 0.34, "E2", 9.0, "0");
    s.on(drops).line(Flageolet, 0.48, 0, &format!("{dripping} | E6:4 C6:5 | r:5 A5:1 E6:3 | r:2 D6:7 | r:6 B5:3"));
    s.on(drops).line(Celesta, 0.34, 0, &again("r:2 A5:3 E6:4 | r:9 | r:6 G5:3 | r:4 B5:5", 2));
    s.on(bowls).line(Bell, 0.46, 0, "A3:9 | r:9 | r:3 E4:6 | r:9 | A3:9 | r:9 | r:9 | r:3 B3:6");
    s.on(horn).line(Horn, 0.50, 0, "r:3 A3:3 C4:3 | E4:9 | D4:6 B3:3 | B3:6 r:3 | r:3 A3:3 C4:3 | F4:6 E4:3 | D4:6 E4:3 | B3:9");
    s.on(pulse).arp(Pizzicato, 0.42, "E2", 1.0, "0 . . . 2 . 3 . .");
    s.on(skins).drum(BigFrame, 0.44, 1.0, "X.....o.. | ..o.....t");

    s.section("thaw", "A | E/G# | G6 | D/F# | A | D | G G D/F# | A");
    s.on(bed).pad(Strings, 0.36, 3, "E3").arp(Strings, 0.34, "E2", 3.0, "0 _ _");
    let light = "1:3 2:3 5:3 | 5:6 r:3 | 7:3 6:3 4:3 | 6:6 r:3 | 8:3 9:3 10:3 | 8:6 6:3 | 7:3 9:3 6:3 | 8:6 r:3";
    s.on(choir).line(Choir, 0.72, 0, &sun.sing(light));
    s.on(fiddle).line(Fiddle, 0.60, 0, &sun.sing(light));
    s.on(high).hairpin(0.9, 1.2).line(Choir, 0.46, 0, "C#5:9 | B4:9 | D5:9 | D5:9 | E5:9 | F#5:6 D5:3 | D5:9 | C#5:9");
    s.on(horn).line(Horn, 0.50, 0, "E3:6 A3:3 | B3:9 | G3:6 B3:3 | A3:9 | A3:6 C#4:3 | D4:6 A3:3 | B3:6 A3:3 | A3:9");
    s.on(bowls).line(Bell, 0.46, 0, "A4:9 | r:6 E4:3 | r:9 | r:6 D4:3 | A4:9 | r:9 | r:9 | r:3 A4:3 E4:3");
    s.on(drops).line(Celesta, 0.40, 0, "r:3 E5:1 A5:1 C#6:4 | r:9 | r:3 D5:1 G5:1 B5:4 | r:9 | r:3 E5:1 A5:1 C#6:4 | r:3 F#5:1 A5:1 D6:4 | r:9 | r:3 E5:1 A5:1 E6:4");
    s.on(pulse).arp(Pizzicato, 0.44, "E2", 1.0, "0 . . 2 . . 3 . .");
    s.on(skins).drum(BigFrame, 0.48, 1.0, "X..o..x.t | X..o....t");

    s.section("stillness", "Am7 | % | Em7 | %");
    s.on(bed).hairpin(1.0, 0.7).line(BowedMetal, 0.50, 0, "A3+E4:18 | B3+E4:18").arp(Strings, 0.34, "E2", 9.0, "0");
    s.on(bowls).line(Bell, 0.50, 0, "A3:9 | r:9 | r:3 E4:6 | r:9");
    s.on(pulse).arp(Pizzicato, 0.40, "E2", 1.0, "0 . . . . . 2 . .");
    s.on(skins).drum(BigFrame, 0.40, 1.0, "X........ | ......o..");

    parts::edge(&mut s, "Em | %", 2, 0.7).line(Tremolo, 0.46, 0, "E6+B6:9 | E6+A6:9");
    parts::heart(&mut s, 0.5, "X.x......X.x......");
    parts::hunted(&mut s, "Am | %", 2, 0.4).line(
        Spiccato,
        0.54,
        0,
        "A2:1 A2:1 C3:1 A2:.5 A2:.5 G2:.5 A2:1 A2:1 D3:1 C3:.5 A2:.5 G2:.5 | A2:1 A2:1 C3:1 A2:.5 A2:.5 G2:.5 A2:1 E3:1 D3:1 C3:.5 B2:.5 G2:.5",
    );
    parts::drone(&mut s, 2, 0.5).line(Choir, 0.50, 0, "A2+E3:18").line(BigFrame, 0.50, 0, "C4:4.5 C4:4.5 | C4:4.5 C4:2.5 C#4:2");
    parts::chase(&mut s, 2, 0.4)
        .drum(BigFrame, 0.66, 0.5, "X...x.X..X..xx.X.x")
        .drum(MidDrum, 0.50, 0.5, "..x...x.x..x...x.x")
        .drum(HighDrum, 0.36, 0.5, "x.o.x.o.ox.o.x.oxo")
        .line(Horn, 0.60, 0, "A3:1 B3:1 E4:2.5 r:4.5 | A3:1 B3:1 E4:2.5 D4:1 B3:1 C4:2.5");
    parts::glow(&mut s, "Em | % | % | %", 4)
        .line(Chime, 0.44, 0, "E6:2 A6:1 E7:6 | r:3 B6:2 A6:1 E6:3 | E6:2 B6:1 A6:6 | r:6 E7:3")
        .octave(-1)
        .line(Flageolet, 0.40, 0, "r:3 E6:2 A6:1 E7:3 | r:9 | r:3 E6:2 B6:1 A6:3 | r:9");
    parts::voices(&mut s, 2).line(Choir, 0.36, 0, "E4+A4+E5:18 | E4+B4+E5:18");
    parts::ache(&mut s, "Am | % | Fmaj7/A | %", 4, 0.7)
        .line(Strings, 0.40, 0, "A2+E3:18 | A2+F3:18")
        .line(Fiddle, 0.52, 0, &above.sing("-6:2 -5:1 -4:6 | -2:2 -4:1 -5:6 | r:3 -6:3 -4:3 | -2:6 r:3"));
    s
}

fn combat() -> Piece {
    let (high, low) = (Scale::new("A4", "dorian"), Scale::new("A3", "dorian"));
    let call = "1:2 2:2 5:5 | 7:2 6:2 4:2 5:3 | 8:2 7:2 5:2 6:3 | 2:6 5:1 6:1 7:1 | 1:2 2:2 5:5 | 7:2 8:2 9:2 6:3 | 10:2 9:2 8:2 6:3 | 4:2 2:2 1:5";
    let answer = "5:2 7:2 10:5 | 9:2 8:2 7:2 4:3 | 5:2 6:2 8:2 7:3 | 5:2 4:2 2:5 | 5:2 7:2 10:2 11:3 | 12:2 11:2 9:2 7:3 | 8:2 6:2 4:2 6:3 | 5:6 r:3";
    let verse = "Am | G | Am | Em | Am/C | G | D | Am";
    let reply = "C | G/B | Am | Em | C | G/B | D | Esus4";
    let drive = "0! 0 2! 0 3! 0 2! 0 0";
    let mut s = Piece::new(Music::Combat, 304.0, 9, "Am");
    s.loops = vec![(4, 44)];
    let ostinato = s.layer(Layer::new("ostinato", -4.0).pan(0.2).hall(0.25));
    let bass = s.layer(Layer::new("bass", -6.5).rate(Low).hall(0.1));
    let frame = s.layer(Layer::new("frame", -3.0).cell(2).hall(0.2).fade(Danger, -0.4, 0.30));
    let mids = s.layer(Layer::new("mids", -5.0).cell(2).pan(-0.1).hall(0.22).fade(Danger, 0.10, 0.40).fade(Wounded, 1.3, 0.6));
    let highs = s.layer(Layer::new("highs", -10.0).rate(High).pan(0.3).hall(0.15).fade(Danger, 0.30, 0.60).fade(Wounded, 1.2, 0.5));
    let air = s.layer(Layer::new("air", -9.0).rate(High).pan(0.15).hall(0.25).fade(Danger, 0.05, 0.40));
    let fiddles = s.layer(Layer::new("fiddles", 0.0).cell(4).pan(-0.15).wide(0.3).hall(0.35).fade(Danger, -0.2, 0.35).fade(Wounded, 1.2, 0.5).melody());
    let horns = s.layer(Layer::new("horns", -2.0).rate(Low).cell(4).pan(0.25).hall(0.4).fade(Danger, 0.35, 0.65).fade(Wounded, 1.1, 0.5));
    let chords = s.layer(Layer::new("chords", -8.0).rate(Low).cell(2).wide(0.8).hall(0.4).fade(Danger, -0.4, 0.3));
    let choir = s.layer(Layer::new("choir", -5.0).rate(Low).cell(4).wide(0.8).hall(0.5).fade(Danger, 0.60, 0.90));
    let bells = s.layer(Layer::new("bells", -7.0).cell(4).pan(0.35).hall(0.5).fade(Danger, 0.70, 0.95));

    s.section("alarm", "Am | % | G | Em");
    s.on(air).hit(Cymbal, 0.60, 0.0);
    s.on(ostinato).arp(Spiccato, 0.64, "E3", 1.0, drive);
    s.on(bass).arp(Bass, 0.68, "E1", 1.0, "0! . 0 . 0 . 0! . 0");
    s.on(frame).drum(BigFrame, 0.90, 1.0, "X...x.X.. | X..xx.X.x").drum(Taiko, 0.60, 1.0, "X.....X.. | X.....X..");
    s.on(mids).drum(MidDrum, 0.58, 1.0, "..x...x.x");
    s.on(highs).drum(HighDrum, 0.42, 0.5, "x.o.x.o.x.o.x.oox.");
    s.on(chords).pad(Strings, 0.40, 3, "E3");
    s.on(bells).line(TubularBell, 0.70, 0, "E4:9 | r:9 | r:9 | B4:9");

    for (name, harmony, song, back) in [
        ("call", verse, call, "r:9 | 1:2 2:2 5:5 | r:9 | r:4 6:2 2:3 | r:9 | 2:2 4:2 6:5 | r:9 | r:4 1:2 5:3"),
        ("answer", reply, answer, "r:9 | 2:2 4:2 7:5 | r:9 | 2:2 3:2 5:5 | r:9 | 2:2 4:2 7:5 | r:9 | 5:2 6:2 9:5"),
    ] {
        s.section(name, harmony);
        s.on(fiddles).line(Fiddle, 0.78, 0, &high.sing(song)).line(Strings, 0.50, 0, &high.sing(song));
        s.on(horns).line(Horn, 0.84, 0, &low.sing(back));
        s.on(ostinato).arp(Spiccato, 0.60, "E3", 1.0, drive);
        s.on(bass).arp(Bass, 0.68, "E1", 1.0, "0! . 0 . 0 . 0! . 0");
        s.on(frame).drum(BigFrame, 0.88, 1.0, "X...x.X.. | X..xx.X.x").drum(Taiko, 0.60, 1.0, "X.....X.. | X.....X..");
        s.on(mids).drum(MidDrum, 0.56, 1.0, "..x...x.x | ..x.x.xxx");
        s.on(highs).drum(HighDrum, 0.40, 0.5, "x.o.x.o.x.o.x.oox.").drum(Shaker, 0.34, 1.0, "x.x.x.xox");
        s.on(chords).pad(Strings, 0.38, 3, "E3");
        s.on(bells).line(TubularBell, 0.64, 0, "E4:9 | r:9 | r:9 | r:9 | E4:9 | r:9 | r:9 | r:9");
    }
    s.on(air).swell_out(0.5);

    // The ground goes: no tune, the drums of both sides of the valley against each other.
    s.section("slide", "Am | % | F/A | % | Am | % | Bb/A | %");
    s.on(air).hit(Cymbal, 0.46, 0.0).swell_out(0.62);
    s.on(fiddles).line(Fiddle, 0.74, 0, "r:4 A4+E5:2 A4+E5:3 | r:9 | r:4 A4+F5:2 A4+F5:3 | r:9 | r:4 A4+E5:2 A4+E5:3 | A5:2 G5:2 E5:5 | r:4 Bb4+F5:2 Bb4+F5:3 | A5:2 Bb5:2 D6:2 F6:3");
    s.on(horns).line(Horn, 0.80, 0, "r:9 | A3+E4:4 A3+E4:5 | r:9 | A3+F4:4 A3+F4:5 | r:9 | A3+E4:4 A3+E4:5 | r:9 | D4+F4:4 D4+F4:5");
    s.on(ostinato).arp(Spiccato, 0.60, "E3", 1.0, "0! . 0 . 0 . 2! 0 0");
    s.on(bass).arp(Bass, 0.70, "E1", 1.0, "0! . . . 0 . 0! . .");
    s.on(frame).drum(BigFrame, 0.90, 1.0, "X.x.x.X.. | ....x.X.x").drum(Taiko, 0.60, 1.0, "X........ | ....x.X..");
    s.on(mids).drum(MidDrum, 0.54, 1.0, "......xxx | x.x.x.xxx");
    s.on(highs).hairpin(0.7, 1.1).drum(HighDrum, 0.42, 0.5, "xoxoxoxoxoxoxoxoxx");
    s.on(chords).pad(Strings, 0.38, 3, "E3");

    // The ledges again, each call higher than the last one.
    let climb = "C5:2 D5:2 G5:5 | F5:2 D5:2 Bb4:2 D5:3 | Eb5:2 F5:2 Bb5:5 | A5:2 G5:2 F5:2 C5:3
        | G5:2 A5:2 D6:5 | C6:2 Bb5:2 G5:2 E5:3 | A5:2 C6:2 F6:5 | E6:2 D6:2 C6:2 G5:3
        | F#5:2 A5:2 D6:5 | B5:2 A5:2 G5:2 B5:3 | C6:2 B5:2 A5:5 | B5:2 A5:2 G5:2 E5:3
        | F#5:2 A5:2 D6:5 | E6:2 D6:2 B5:2 G5:3 | A5:2 B5:2 E6:5 | D6:2 B5:2 G#5:5";
    s.section("ledges", "Cm | Bb | Eb | F | Gm | C | F | C | D | G | Am | Em | D | G | Esus4 | E");
    s.on(air).hit(Cymbal, 0.62, 0.0).hit(Cymbal, 0.48, 72.0);
    s.on(fiddles).line(Fiddle, 0.82, 0, climb).line(Strings, 0.56, 0, climb);
    s.on(horns).line(
        Horn,
        0.82,
        0,
        "G3:9 | D4:4 F4:5 | Bb3:9 | C4:4 F4:5 | D4:9 | E4:4 G4:5 | F4:4 C4:5 | G4:4 E4:5
        | F#4:9 | G4:4 D4:5 | A3:2 B3:2 E4:5 | G4:4 E4:5 | F#4:9 | G4:4 B4:5 | A4:4 E4:5 | B4:4 G#4:5",
    );
    s.on(choir).pad(Choir, 0.50, 3, "G3");
    s.on(chords).pad(Strings, 0.38, 3, "E3");
    s.on(ostinato).arp(Spiccato, 0.62, "D3", 1.0, drive);
    s.on(bass).arp(Bass, 0.70, "E1", 1.0, "0! . 0 . 0 . 0! . 0");
    s.on(frame).drum(BigFrame, 0.92, 1.0, "X.x.x.X.. | X..xx.X.x").drum(Taiko, 0.66, 1.0, "X.....X.. | X...x.X..");
    s.on(mids).drum(MidDrum, 0.56, 1.0, "..x...x.x | ..x.x.xxx");
    s.on(highs).drum(HighDrum, 0.40, 0.5, "x.o.x.o.x.o.x.oox.").drum(Shaker, 0.34, 1.0, "x.x.x.xox");
    s.on(bells).line(TubularBell, 0.66, 0, "G4:9 | r:9 | r:9 | r:9 | G4:9 | r:9 | r:9 | r:9 | F#4:9 | r:9 | E4:9 | r:9 | F#4:9 | r:9 | E4:9 | r:9");

    parts::fight::edge(&mut s, "Am | %", 2, 0.5).line(Tremolo, 0.50, 0, "E6+A6:18");
    parts::fight::heart(&mut s, 1.0, "X.x......");
    parts::fight::ache(&mut s, "Am | % | % | %", 4, 0.6).line(Choir, 0.50, 0, "A2+E3:36").line(Strings, 0.44, 0, "A1:36");
    s
}
