//! The sky in pieces: variations on the tune of Marenza, which lies somewhere below the clouds.
//!
//! - Explore (E lydian, 7/4 in threes and fours): its bars have a beat too many, so the tune floats. An air for hammered dulcimer or
//!   long-necked lute, a double in quavers, its reflection upside down in C sharp minor, seven planets that only turn, and a look down at
//!   the port in G major.
//! - Temple (C sharp minor, 6/4, in bars as long as those outside): clockwork, glass, and organ pipes that play the tune at half speed.
//! - Combat (C sharp minor, 7/4, half as fast again): the motif in a single breath of wind; its major form opens the clouds.
//! - Boss (C sharp minor, 12/8): the Simurgh, whose lament is the reflection. Feathers over the beat of wings; thunder, which breaks the bar
//!   into 3+3+2+2+2; the dark, out of which the tune rises in E when the bonds give way.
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

pub fn suite() -> Suite {
    Suite::new([explore(), temple(), combat(), boss()])
}

fn above(tonic: &str) -> Scale {
    Scale::new(tonic, "lydian")
}
fn below(tonic: &str) -> Scale {
    Scale::new(tonic, "minor")
}

/// Under the tune the bass comes down a scale and climbs back at the end.
const SKY: &str = "Emaj7 | B/E | B/D# | C#m7 | F#/A# | E/G# | Amaj7#11 | Eadd9";

fn explore() -> Piece {
    let air = "1:2 2:1 3:4 | 5:2 3:1 2:4 | 0:2 1:1 2:2 5:2 | 3:4 r:3 | 4:2 3:1 2:2 -1:2 | -2:2 1:1 3:4 | 1:2 -1:1 0:2 2:2 | 1:4 r:3";
    let (high, mid) = (above("E5"), above("E4"));
    let mut s = Piece::new(Music::Explore, 108.0, 7, "E");
    s.entries = vec![0, 20];
    let bed = s.layer(parts::calm(Layer::new("bed", -7.0).rest().rate(Low).wide(0.8).hall(0.55)).fade(Peril, 1.5, 0.2));
    let orbit = s.layer(parts::calm(Layer::new("orbit", -9.0).rest().rate(Low).pan(0.35).hall(0.7)).fade(Peril, 0.7, 0.3));
    let santur = s.layer(parts::calm(Layer::new("santur", 0.0).cell(4).pan(0.1).hall(0.45)).fade(Peril, 0.7, 0.3).pass(0, 2).melody());
    let saz = s.layer(parts::calm(Layer::new("saz", -1.0).cell(4).pan(-0.1).hall(0.4)).fade(Peril, 0.7, 0.3).pass(1, 2).melody());
    let glass = s.layer(parts::calm(Layer::new("glass", 0.0).rate(Low).cell(4).pan(-0.15).hall(0.6)).fade(Peril, 0.7, 0.3).melody());
    let double = s.layer(parts::calm(Layer::new("double", -2.0).cell(4).pan(-0.1).hall(0.35)).fade(Motion, 0.10, 0.35).fade(Peril, 0.7, 0.3).pass(0, 2).melody());
    let strings = s.layer(parts::calm(Layer::new("strings", 0.0).cell(4).pan(0.1).wide(0.5).hall(0.5)).fade(Motion, 0.05, 0.30).fade(Peril, 0.7, 0.3).melody());
    let counter = s.layer(parts::calm(Layer::new("counter", -7.0).rate(Low).cell(4).pan(0.2).wide(0.4).hall(0.55)).fade(Motion, 0.20, 0.50).fade(Peril, 0.7, 0.3));
    let strum = s.layer(parts::calm(Layer::new("strum", -9.0).rate(Low).pan(-0.4).hall(0.35)).fade(Motion, 0.15, 0.45).fade(Peril, 0.7, 0.3));
    let bass = s.layer(parts::calm(Layer::new("bass", -8.0).rate(Low).hall(0.2)).fade(Motion, 0.20, 0.55).fade(Peril, 0.8, 0.4));
    let skins = s.layer(parts::calm(Layer::new("skins", -9.0).rate(Low).hall(0.3)).fade(Motion, 0.35, 0.70).fade(Peril, 0.6, 0.2));
    let gears = s.layer(parts::calm(Layer::new("gears", -14.0).rate(High).pan(0.35).hall(0.2)).fade(Motion, 0.55, 0.90).fade(Peril, 0.6, 0.2));
    let wind = s.layer(parts::calm(Layer::new("wind", -8.0).pan(-0.2).wide(0.3).hall(0.35)).fade(Motion, 0.70, 1.0).fade(Peril, 0.6, 0.2));

    let (plucks, steps) = ("0 . 2 3 . 2 | 4 . 3 2 . 3 2 .", "0 . . 2 . 0 .");
    let (skin, tick, gust) = ("x..t..|x.t.x.t.", "o..o..|o.o.x.o.", "0! . 1 2 . 1 | 3! . 2 . 1 . 2 1");

    s.section("clouds", "Eadd9 | % | F#/E | Eadd9");
    s.on(bed).pad(Pad, 0.44, 3, "B3");
    s.on(orbit).line(Flageolet, 0.52, 0, "r:3 B5:4 | r:5 E6:2 | r:3 C#6:4 | r:7");
    s.on(glass).line(Glass, 0.42, 0, "r:7 | r:2 G#4:1 B4:4 | r:7 | r:2 F#4:1 G#4:4");
    s.on(bass).arp(Pizzicato, 0.42, "E2", 1.0, "0 . . . . . .");

    // The tune of the port with time to spare.
    s.section("air", SKY);
    s.on(bed).pad(Pad, 0.42, 3, "B3");
    s.on(santur).line(Santur, 0.62, 0, &high.sing(air));
    s.on(saz).line(
        Saz,
        0.56,
        0,
        &mid.sing("1:2 2:1 3:3 2:.5 3:.5 | 5:2 3:1 2:4 | 0:2 1:1 2:2 5:1 4:1 | 3:4 r:3 | 4:2 3:1 2:2 -1:2 | -2:2 1:1 3:3 2:.5 1:.5 | 1:2 -1:1 0:2 2:2 | 1:4 r:3"),
    );
    s.on(orbit).line(Flageolet, 0.44, 3, "r:4 B5:1 D#6:2").line(Flageolet, 0.44, 7, "r:4 B5:1 F#6:2");
    s.on(strum).arp(Saz, 0.42, "B2", 0.5, plucks);
    s.on(bass).arp(Pizzicato, 0.46, "G#2", 1.0, steps);
    s.on(skins).drum(FrameDrum, 0.46, 0.5, skin);
    s.on(gears).drum(Rim, 0.34, 0.5, tick);

    // The same bars in quavers. Every other time the lute sits it out, and only the company is left.
    s.section("double", SKY);
    s.on(bed).pad(Pad, 0.42, 3, "B3");
    s.on(double).line(
        Saz,
        0.60,
        0,
        &mid.sing(
            "1:.5 0 1 2 3 2 3:2 5:.5 4 3 4 | 5:.5 6 5 4 3 4 2:2 3:.5 2 1 2 | 0:.5 -1 0 1 2 1 2:1 5:1 4:.5 5 6 5 | 3:4 r:3
            | 4:.5 5 4 3 2 3 2:1 -1:1 0:.5 1 2 0 | -2:1 1:1 2:1 3:2 5:2 | 6:.5 5 3 1 -1 1 0:2 2:1 0:1 | 1:4 r:3",
        ),
    );
    s.on(counter).line(Horn, 0.44, 0, "G#3:7 | F#3:7 | B3:3 F#3:4 | G#3:7 | C#4:7 | B3:7 | C#4:3 D#4:4 | B3:7");
    s.on(strum).arp(Saz, 0.42, "B2", 0.5, plucks);
    s.on(bass).arp(Pizzicato, 0.46, "G#2", 1.0, steps);
    s.on(skins).drum(FrameDrum, 0.50, 0.5, skin);
    s.on(gears).drum(Rim, 0.34, 0.5, tick);
    s.on(wind).arp(Spiccato, 0.40, "E3", 0.5, gust);

    // Mirror Pool: every step of the tune goes the other way.
    s.section("mirror", "C#m | A6 | F#m | C#m/G# | B | C#m7 | F#m9 | G#sus4");
    s.on(glass).line(
        Glass,
        0.60,
        0,
        &below("C#5").sing("5:2 4:1 3:4 | 1:2 3:1 4:4 | 6:2 5:1 4:2 1:2 | 3:4 r:3 | 2:2 3:1 4:2 7:2 | 8:2 5:1 3:4 | 5:2 7:1 6:2 4:2 | 5:4 r:3"),
    );
    s.on(bed).pad(Pad, 0.40, 3, "G#3");
    s.on(strum).arp(Saz, 0.40, "B2", 0.5, "0 . . 2 . . | 3 . . . 2 . . .");
    s.on(counter).line(Strings, 0.40, 0, "C#4:7 | C#4:7 | A3:7 | G#3:7 | F#3:7 | G#3:7 | A3:7 | G#3:7");
    s.on(bass).arp(Pizzicato, 0.44, "G#2", 1.0, "0 . . 0 . . .");
    s.on(skins).drum(FrameDrum, 0.40, 0.5, "x.....|o...t...");

    // Seven planets, no tune. The horn holds the Dawn motif, one bar for every note.
    s.section("planets", "E | F#/E | C#m7 | G#m7 | Emaj7/G# | F#/A# | B | %");
    s.on(bed).pad(Pad, 0.40, 3, "B3");
    s.on(counter).hairpin(0.8, 1.2).line(Horn, 0.48, 0, "E4:7 | F#4:7 | G#4:7 | B4:7 | G#4:7 | F#4:7 | F#4:5 D#4:2 | B3:7");
    s.on(orbit).line(
        Flageolet,
        0.48,
        0,
        "B5:3 E6:4 | C#6:3 F#6:4 | B5:3 E6:4 | B5:3 D#6:4 | B5:3 E6:4 | C#6:3 F#6:4 | B5:3 D#6:4 | B5:7",
    );
    s.on(strum).arp(Saz, 0.44, "B2", 0.5, "0 2 4 3 . 2 | 0 2 4 3 . 2 4 3");
    s.on(bass).arp(Pizzicato, 0.48, "G#2", 1.0, steps);
    s.on(skins).drum(FrameDrum, 0.50, 0.5, skin);
    s.on(gears).drum(Rim, 0.36, 0.5, "x.oo.o|x.oo.oxo");
    s.on(wind).arp(Spiccato, 0.44, "E3", 0.5, gust).drum(Taiko, 0.36, 1.0, "x..|x.o.");

    // A hole in the clouds, and the port in the sun far below.
    s.section("port", "Cmaj7 | D | Bm7 | Em7 | Am7 | G/B | Cadd9 | D");
    s.on(strings).hairpin(0.85, 1.05).line(
        Strings,
        0.70,
        0,
        &Scale::new("G4", "major").sing("1:2 2:1 3:4 | 5:2 3:1 2:4 | 0:2 1:1 2:2 5:2 | 3:4 r:3 | 4:2 5:1 6:2 5:2 | 3:2 5:1 8:4 | 6:2 5:1 3:2 1:2 | 2:4 r:3"),
    );
    s.on(orbit).line(Flageolet, 0.44, 3, "r:4 B5:1 D6:2").line(Flageolet, 0.44, 7, "r:4 A5:1 D6:2");
    s.on(bed).pad(Pad, 0.40, 3, "B3");
    s.on(counter).line(Horn, 0.44, 0, "E4:7 | F#4:7 | D4:7 | B3:7 | C4:7 | D4:7 | E4:7 | D4:3 F#4:4");
    s.on(strum).arp(Saz, 0.44, "B2", 0.5, plucks);
    s.on(bass).arp(Pizzicato, 0.48, "G#2", 1.0, steps);
    s.on(skins).drum(FrameDrum, 0.50, 0.5, skin);
    s.on(gears).drum(Rim, 0.34, 0.5, tick);
    s.on(wind).arp(Spiccato, 0.42, "E3", 0.5, gust).drum(Taiko, 0.36, 1.0, "x..|x.o.");

    s.section("dusk", "Emaj7 | B/E | Eadd9 | %");
    s.on(bed).pad(Pad, 0.42, 3, "B3");
    s.on(glass).line(Glass, 0.46, 0, &high.sing("1:2 2:1 3:4 | 5:2 3:1 2:4 | 1:7 | r:7"));
    s.on(bass).arp(Pizzicato, 0.42, "E2", 1.0, "0 . . . . . .");

    parts::edge(&mut s, "E5 | %", 2, 0.6).line(Tremolo, 0.48, 0, "E6:7 | F#6:7").line(Glass, 0.44, 0, "r:3 E6:4 | r:3 F#6:4");
    parts::heart(&mut s, 0.5, "X.x....X.x....");
    parts::hunted(&mut s, "C#5 | %", 2, 0.3)
        .line(Spiccato, 0.56, 0, "C#3:.5 C#3 C#3 E3 C#3 B2 C#3 C#3 E3 C#3 D3 C#3 B2 C#3 | C#3:.5 C#3 C#3 E3 C#3 B2 C#3 C#3 G#3 E3 D3 C#3 D3 B2")
        .drum(Rim, 0.44, 1.0, "x.ox.oo");
    parts::drone(&mut s, 2, 0.4).line(Strings, 0.50, 0, "C#2+G#2:14 |").drum(Taiko, 0.38, 1.0, "x..x...|x..x..o");
    parts::chase(&mut s, 2, 0.3)
        .drum(MidDrum, 0.50, 0.5, "x..x.ox.x.ox.o|x..x.ox.x.oxxx")
        .drum(Taiko, 0.60, 1.0, "X..X...")
        .line(Santur, 0.60, 0, "r:3 C#6:.25 B5 A5 G#5 F#5 E5 D5 C#5 r:2 | r:3 E6:.25 C#6 B5 A5 G#5 F#5 E5 D5 r:2")
        .line(Horn, 0.58, 0, "G#3:3 A3:4 | G#3:3 B3:2 A3:2");

    parts::glow(&mut s, "E5 | % | % | %", 4)
        .line(Chime, 0.44, 0, "E6:1 B6 r E7:4 | r:3 B6:1 F#6 B6:2 | E6:1 B6 r F#7:4 | r:3 E7:1 B6:3")
        .line(Santur, 0.34, 0, "r:3 E5:.5 B5 E6 B5 E5 B5 E6 B5 | r:7 | r:3 F#5:.5 B5 F#6 B5 F#5 B5 F#6 B5 | r:7");
    parts::voices(&mut s, 4).line(Choir, 0.36, 0, "F#4:14 | | F#4+F#5:14 |");
    parts::ache(&mut s, "C#m | Amaj7/C# | F#m/C# | G#sus4", 4, 0.55)
        .arp(Strings, 0.38, "G#2", 7.0, "0")
        .pad(Pad, 0.40, 3, "G#3")
        .line(Fiddle, 0.56, 0, &below("C#5").sing("5:2 4:1 3:4 | 1:2 0:1 -1:4 | 4:2 3:1 1:4 | 2:4 1:3"));
    s
}

fn temple() -> Piece {
    let mut s = Piece::new(Music::Temple, 92.5, 6, "C#m");
    let (high, mid) = (below("C#5"), below("C#4"));
    s.entries = vec![0, 12];
    let bed = s.layer(parts::calm(Layer::new("bed", -8.0).rest().rate(Low).cell(1).wide(0.6).hall(0.7)).fade(Peril, 1.5, 0.2));
    let gears = s.layer(parts::calm(Layer::new("gears", -8.0).rest().rate(Low).pan(0.35).hall(0.6)).fade(Peril, 0.8, 0.4));
    let glass = s.layer(parts::calm(Layer::new("glass", 0.0).rate(Low).cell(4).pan(0.1).hall(0.65)).fade(Peril, 0.8, 0.4).melody());
    let pipes = s.layer(parts::calm(Layer::new("pipes", -2.0).rate(Low).cell(2).pan(-0.15).hall(0.7)).fade(Peril, 0.8, 0.4).melody());
    let santur = s.layer(parts::calm(Layer::new("santur", -1.0).cell(4).pan(0.15).hall(0.6)).fade(Peril, 0.8, 0.4).melody());
    let strum = s.layer(parts::calm(Layer::new("strum", -9.0).rate(Low).pan(-0.4).hall(0.5)).fade(Motion, 0.10, 0.45).fade(Peril, 0.8, 0.4));
    let bass = s.layer(parts::calm(Layer::new("bass", -7.0).rate(Low).hall(0.3)).fade(Motion, 0.25, 0.60));
    let ticks = s.layer(parts::calm(Layer::new("ticks", -12.0).pan(0.2).hall(0.5)).fade(Motion, 0.35, 0.70).fade(Peril, 0.7, 0.3));
    let choir = s.layer(parts::calm(Layer::new("choir", -7.0).rate(Low).wide(0.6).hall(0.7)).fade(Motion, 0.20, 0.55).fade(Peril, 0.8, 0.4));
    let tread = s.layer(parts::calm(Layer::new("tread", -9.0).rate(Low).hall(0.5)).fade(Motion, 0.50, 0.85).fade(Peril, 0.7, 0.3));

    // Two wheels: one turns in threes, the other in twos.
    let (wheel, slow) = ("4 . 3 . 5 . 4 . 3 . 5 .", "0 . . 2 . .");
    let (tick, step) = ("t..o..|t..o.o", "x.....|o.....");

    s.section("works", "C#m7 | % | Amaj7/C# | %");
    s.on(bed).pad(Organ, 0.34, 3, "E3");
    s.on(gears).arp(Flageolet, 0.44, "C#4", 0.5, wheel);
    s.on(bass).arp(Bass, 0.42, "C#2", 1.0, "0 . . . . .");
    s.on(ticks).drum(Rim, 0.40, 0.5, tick);

    s.section("hours", "C#m | G#m7 | B | Amaj7 | B7 | C#m/G# | Aadd9 | C#m");
    s.on(glass).line(
        Glass,
        0.60,
        0,
        &high.sing("1:2 2:1 3:3 | 5:2 3:1 2:3 | 0:2 1:1 2:2 5:1 | 3:4 r:2 | 4:2 3:1 2:2 -1:1 | -2:2 1:1 3:3 | 1:2 -1:1 0:2 2:1 | 1:4 r:2"),
    );
    s.on(bed).pad(Organ, 0.34, 3, "E3");
    s.on(gears).line(Flageolet, 0.42, 3, "r:3 E6:1 G#6:2").line(Flageolet, 0.42, 7, "r:3 G#5:1 C#6:2");
    s.on(strum).arp(Saz, 0.42, "B2", 0.5, "0 . 2 . 3 . 4 . 3 . 2 .");
    s.on(bass).arp(Bass, 0.46, "G#1", 1.0, slow);
    s.on(ticks).drum(Rim, 0.40, 0.5, tick);
    s.on(tread).drum(Taiko, 0.38, 0.5, step);

    // The pipes play the tune at half speed, and glass answers each of its steps.
    s.section("pipes", "C#m | Amaj7 | E/G# | B | G#m7 | G#m7/D# | Amaj7 | G#7sus4");
    s.on(pipes).line(Organ, 0.50, 0, &mid.sing("1:4 2:2 | 3:6 | 5:4 3:2 | 2:6 | 0:4 1:2 | 2:4 5:2 | 3:6 | 4:4 2:2"));
    s.on(glass).line(Glass, 0.46, 0, &high.sing("r:6 | 1:2 2:1 3:3 | r:6 | 7:2 5:1 4:3 | r:6 | 5:2 3:1 2:3 | r:6 | 4:2 2:1 1:3"));
    s.on(choir).pad(Choir, 0.36, 3, "E3");
    s.on(gears).arp(Flageolet, 0.38, "C#4", 0.5, "4 . . . 5 . . . 3 . . .");
    s.on(strum).arp(Saz, 0.42, "B2", 0.5, "0 . 2 . 3 . 4 . 3 . 2 .");
    s.on(bass).arp(Bass, 0.46, "G#1", 1.0, slow);
    s.on(ticks).drum(Rim, 0.40, 0.5, tick);
    s.on(tread).drum(Taiko, 0.38, 0.5, step);

    // The dark hall: the works stand still.
    s.section("shade", "C#m | % | Dmaj7/C# | % | C#m | % | Dmaj7/C# | G#7sus4");
    s.on(bed).pad(Pad, 0.40, 3, "E3").arp(Strings, 0.34, "C#2", 6.0, "0");
    s.on(santur).line(Santur, 0.40, 0, "r:6 | r:2 G#5:1 E5:3 | r:6 | r:2 A5:1 F#5:3 | r:6 | r:2 C#6:1 G#5:3 | r:2 A5:1 D5:3 | r:2 C#5:1 D#5:3");
    s.on(choir).line(Choir, 0.36, 0, "C#3+G#3:6 | C#3+G#3:6 | D3+A3:6 | D3+A3:6 | C#3+G#3:6 | C#3+G#3:6 | D3+A3:6 | C#3+G#3:6");
    s.on(bass).arp(Bass, 0.44, "G#1", 1.0, "0 . . . . .");
    s.on(ticks).drum(Rim, 0.36, 0.5, "t.....|......");
    s.on(tread).drum(Taiko, 0.40, 0.5, "x.....|......");

    // The dome lights up in A, with the tune in major.
    s.section("stars", "Amaj7 | E/A | E/G# | F#m7 | B/D# | A/C# | Dmaj7#11 | Aadd9");
    s.on(santur).line(
        Santur,
        0.58,
        0,
        &above("A4").sing("1:2 2:1 3:3 | 5:2 3:1 2:3 | 0:2 1:1 2:2 5:1 | 3:4 r:2 | 4:2 3:1 2:2 -1:1 | -2:2 1:1 3:3 | 1:2 -1:1 0:2 4:1 | 3:4 r:2"),
    );
    s.on(glass).line(Glass, 0.40, 0, "r:3 E5:3 | F#5:6 | E5:6 | r:3 A5:2 C#6:1 | B5:6 | A5:6 | F#5:6 | E5:6");
    s.on(bed).pad(Organ, 0.34, 3, "E3");
    s.on(choir).pad(Choir, 0.36, 3, "E3");
    s.on(strum).arp(Saz, 0.44, "B2", 0.5, "0 . 2 3 . 4 . 3 . 2 3 .");
    s.on(bass).arp(Bass, 0.46, "G#1", 1.0, slow);
    s.on(ticks).drum(Rim, 0.40, 0.5, tick);
    s.on(tread).drum(Taiko, 0.38, 0.5, step);

    s.section("still", "C#m7 | % | % | %");
    s.on(bed).pad(Organ, 0.34, 3, "E3");
    s.on(gears).arp(Flageolet, 0.44, "C#4", 0.5, wheel);
    s.on(bass).arp(Bass, 0.42, "C#2", 1.0, "0 . . . . .");

    parts::edge(&mut s, "C#5 | %", 2, 0.7).line(Tremolo, 0.48, 0, "G#5+C#6:6 | G#5+D6:3 G#5+C#6:3");
    parts::heart(&mut s, 0.5, "X.x...X.x...");
    parts::hunted(&mut s, "C#5 | %", 2, 0.4)
        .line(Spiccato, 0.56, 0, "C#3:.5 C#3 C#3 E3 C#3 C#3 D3 C#3 C#3 E3 C#3 B2 | C#3:.5 C#3 C#3 E3 C#3 C#3 G#3 E3 D3 C#3 D3 B2")
        .drum(Rim, 0.44, 0.5, "x..x..|x..x.o");
    parts::drone(&mut s, 2, 0.5).line(Strings, 0.50, 0, "C#2+G#2:12 |").drum(Taiko, 0.38, 1.0, "x..o..");
    parts::chase(&mut s, 2, 0.4)
        .drum(MidDrum, 0.50, 0.5, "x..x.ox..xox|x..x.ox..xxx")
        .drum(Taiko, 0.60, 1.0, "X..X..")
        .line(Horn, 0.58, 0, "G#3:3 A3:3 | G#3:3 B3:2 A3:1");
    parts::glow(&mut s, "C#5 | % | % | %", 4)
        .line(Chime, 0.44, 0, "C#6:1 G#6 C#7:4 | r:2 B6:1 G#6:3 | C#6:1 G#6 D#7:4 | r:2 C#7:1 G#6:3")
        .line(Santur, 0.34, 0, "r:2 C#5:.5 G#5 C#6 G#5 C#5 G#5 C#6 G#5 | r:6 | r:2 D#5:.5 G#5 D#6 G#5 D#5 G#5 D#6 G#5 | r:6");
    parts::voices(&mut s, 4).line(Choir, 0.36, 0, "C#4+G#4:12 | | C#4+G#4+C#5:12 |");
    parts::ache(&mut s, "C#m | Amaj7/C# | F#m/C# | G#sus4", 4, 0.65)
        .arp(Strings, 0.38, "G#2", 6.0, "0")
        .pad(Pad, 0.40, 3, "G#3")
        .line(Fiddle, 0.54, 0, &high.sing("5:2 4:1 3:3 | 1:2 0:1 -1:3 | 4:2 3:1 1:3 | 2:3 1:3"));
    s
}

fn combat() -> Piece {
    let (high, mid) = (below("C#5"), below("C#4"));
    let mut s = Piece::new(Music::Combat, 162.0, 7, "C#m");
    s.loops = vec![(4, 32)];
    let ostinato = s.layer(Layer::new("ostinato", -3.5).pan(-0.2).hall(0.25));
    let bass = s.layer(Layer::new("bass", -6.5).rate(Low).hall(0.1));
    let taiko = s.layer(Layer::new("taiko", -3.5).rate(Low).hall(0.2).fade(Danger, -0.4, 0.30));
    let mids = s.layer(Layer::new("mids", -5.0).pan(-0.1).hall(0.22).fade(Danger, 0.10, 0.40).fade(Wounded, 1.3, 0.6));
    let highs = s.layer(Layer::new("highs", -10.0).rate(High).pan(0.3).hall(0.15).fade(Danger, 0.30, 0.60).fade(Wounded, 1.2, 0.5));
    let air = s.layer(Layer::new("air", -8.0).rate(High).pan(0.15).hall(0.25).fade(Danger, 0.05, 0.40));
    let strings = s.layer(Layer::new("strings", 0.0).cell(4).pan(-0.2).wide(0.5).hall(0.35).fade(Danger, -0.2, 0.35).fade(Wounded, 1.2, 0.5).melody());
    let santur = s.layer(Layer::new("santur", -4.0).cell(4).pan(0.35).hall(0.35).fade(Danger, 0.10, 0.40).fade(Wounded, 1.2, 0.5));
    let horns = s.layer(Layer::new("horns", -2.0).cell(4).pan(0.25).hall(0.35).fade(Danger, 0.35, 0.65).fade(Wounded, 1.1, 0.5));
    let chords = s.layer(Layer::new("chords", -8.0).rate(Low).wide(0.8).hall(0.4).fade(Danger, -0.4, 0.3));
    let choir = s.layer(Layer::new("choir", -6.0).rate(Low).wide(0.8).hall(0.5).fade(Danger, 0.60, 0.90));
    let stabs = s.layer(Layer::new("stabs", -4.0).pan(0.1).hall(0.3).fade(Danger, 0.65, 0.90));

    let gallop = "0! . 0 2! . 0 | 3! 0 2 0 4! 0 2 0";
    let (drum, mid_drum) = ("X..x..|X.x.X.xx", "...x..|..x...x.");
    let (high_drum, low) = ("x.ox.o|xoxoxoxx", "0! . . 0 . . | 0! . 0 . 0 . 0 .");

    s.section("gust", "C#m | % | A | B");
    s.on(air).hit(Cymbal, 0.60, 0.0);
    s.on(ostinato).arp(Spiccato, 0.66, "C#3", 0.5, gallop);
    s.on(bass).arp(Bass, 0.70, "G#1", 0.5, low);
    s.on(taiko).drum(Taiko, 0.90, 0.5, drum);
    s.on(mids).drum(MidDrum, 0.60, 0.5, mid_drum);
    s.on(highs).drum(HighDrum, 0.42, 0.5, high_drum);
    s.on(chords).pad(Strings, 0.40, 3, "G#3");
    s.on(stabs).line(Brass, 0.70, 0, "C#3+G#3+C#4:.75 r:5.25 G#3:1 | r:7 | A2+E3+C#4:.75 r:6.25 | B2+F#3+D#4:.75 r:6.25");

    // The motif in one breath, then a long note.
    s.section("wings", "C#m | G#m7 | Amaj7 | G#7 | C#m | % | B | G#7");
    let rush = "1:1.5 2:.5 3:1 5:2 3:1 2:1 | 0:1.5 1:.5 2:1 5:4 | 6:1.5 5:.5 4:1 3:2 4:1 5:1 | 2:4 r:1 5:.5 6:.5 5:1
        | 1:1.5 2:.5 3:1 5:2 3:1 2:1 | 3:1.5 4:.5 5:1 8:4 | 7:1.5 6:.5 5:1 4:2 6:1 5:1 | 5:4 r:3";
    s.on(strings).line(Strings, 0.80, 0, &high.sing(rush));
    s.on(horns).line(Horn, 0.84, 0, &mid.sing(rush));
    s.on(santur).line(Santur, 0.54, 0, &high.sing("r:7 | r:3 5:.25 5 5 5 5 5 5 5 5 5 5 5 5 5 5 5 | r:7 | r:3 9:.25 8 7 6 5 4 3 2 r:2 | r:7 | r:3 8:.25 8 8 8 8 8 8 8 8 8 8 8 8 8 8 8 | r:7 | r:3 9:.25 8 7 6 5 4 3 2 r:2"));
    s.on(ostinato).arp(Spiccato, 0.62, "C#3", 0.5, gallop);
    s.on(bass).arp(Bass, 0.70, "G#1", 0.5, low);
    s.on(taiko).drum(Taiko, 0.88, 0.5, drum);
    s.on(mids).drum(MidDrum, 0.58, 0.5, mid_drum);
    s.on(highs).drum(HighDrum, 0.40, 0.5, high_drum);
    s.on(chords).pad(Strings, 0.38, 3, "G#3");
    s.on(stabs).line(
        Brass,
        0.72,
        0,
        "C#3+G#3+E4:.75 r:6.25 | r:3 G#2+D#3+B3:.75 r:3.25 | A2+E3+C#4:.75 r:6.25 | r:3 G#2+D#3+C4:.75 r:3.25 | C#3+G#3+E4:.75 r:6.25 | r:3 C#3+G#3+E4:.75 r:3.25 | B2+F#3+D#4:.75 r:6.25 | G#2+D#3+C4:3 G#2+D#3+C4:1 r:3",
    );
    s.on(air).swell_out(0.5);

    // Hawks: they dive in turns, and the basses wait below.
    s.section("hawks", "F#m | % | C#m | % | Dmaj7 | % | G#7sus4 | G#7");
    s.on(air).hit(Cymbal, 0.48, 0.0).swell_out(0.62);
    s.on(strings).line(
        Strings,
        0.78,
        0,
        "C#6:.5 B5 A5 G#5 F#5 G#5 A5:4 | r:3 A5:.5 B5 C#6 A5 F#5:2 | C#6:.5 B5 A5 G#5 F#5 E5 G#5:4 | r:3 G#5:.5 A5 B5 G#5 E5:2
        | D6:.5 C#6 B5 A5 G#5 F#5 A5:4 | r:3 F#5:.5 G#5 A5 C#6 D6:2 | C#6:3 D#6:4 | C6:3 G#5:4",
    );
    s.on(santur).line(
        Santur,
        0.54,
        0,
        "r:7 | C#6:.25 B5 A5 G#5 F#5 E5 D#5 C#5 B4 A4 G#4 F#4 r:4 | r:7 | E6:.25 D#6 C#6 B5 A5 G#5 F#5 E5 D#5 C#5 B4 G#4 r:4
        | r:7 | F#5:.25 A5 D6 A5 F#5 A5 D6 A5 F#5 A5 D6 A5 r:4 | r:7 | D#5:.25 F#5 G#5 C6 D#6 C6 G#5 F#5 D#5 F#5 G#5 C6 r:4",
    );
    s.on(horns).line(Horn, 0.78, 0, "r:3 F#3:1 A3:1 C#4:2 | F#4:3 r:4 | r:3 E3:1 G#3:1 C#4:2 | E4:3 r:4 | r:3 D3:1 F#3:1 A3:2 | D4:3 r:4 | G#3:3 C#4:4 | D#4:7");
    s.on(ostinato).arp(Spiccato, 0.60, "C#3", 0.5, "0! 0 2 0! 0 2 | 0! 0 2 0 3! 0 2 0");
    s.on(bass).arp(Bass, 0.70, "G#1", 0.5, "0! . 0 0! . 0 | 0! . 0 . 0! . 0 0");
    s.on(taiko).drum(Taiko, 0.88, 0.5, "X.xX.x|X.x.X.x.");
    s.on(mids).drum(MidDrum, 0.54, 0.5, "..x..x|...x..xx");
    s.on(highs).drum(HighDrum, 0.42, 0.5, "xoxxox|xoxoxoxx");
    s.on(chords).pad(Strings, 0.40, 3, "G#3");

    // For eight bars the sky opens.
    let song = above("E4").sing("1:2 2:1 3:4 | 5:2 3:1 2:4 | 0:2 1:1 2:2 5:2 | 3:5 1:1 2:1 | 4:2 3:1 2:2 4:2 | 5:2 6:1 8:4 | 6:2 5:1 3:2 4:2 | 3:4 r:3");
    s.section("clearing", "Emaj7 | B/E | B/D# | C#m7 | F#/A# | E/G# | Amaj7 | C#m");
    s.on(air).hit(Cymbal, 0.60, 0.0).hit(Cymbal, 0.45, 28.0);
    s.on(strings).octave(1).line(Strings, 0.82, 0, &song);
    s.on(horns).line(Horn, 0.84, 0, &song);
    s.on(choir).pad(Choir, 0.50, 4, "G#3");
    s.on(chords).pad(Strings, 0.36, 3, "G#3");
    s.on(ostinato).arp(Spiccato, 0.62, "C#3", 0.5, gallop);
    s.on(bass).arp(Bass, 0.72, "G#1", 0.5, low);
    s.on(taiko).drum(Taiko, 0.92, 0.5, drum);
    s.on(mids).drum(MidDrum, 0.58, 0.5, mid_drum);
    s.on(highs).drum(HighDrum, 0.40, 0.5, high_drum);
    s.on(stabs).line(Brass, 0.66, 0, "E3+B3:6 r:1 | E3+B3+F#4:6 r:1 | D#3+B3:6 r:1 | C#3+G#3+E4:6 r:1 | A#2+F#3+C#4:6 r:1 | G#2+E3+B3:6 r:1 | A2+E3+C#4:6 r:1 | C#3+G#3+E4:5 r:2");

    // The eye of the storm.
    s.section("eye", "C#5 | % | C#m | G#7");
    s.on(ostinato).arp(Spiccato, 0.48, "C#3", 0.5, "0! . . 0 . . | 0! . . . 0 . . .");
    s.on(bass).line(Bass, 0.66, 0, "C#2:7 | r:7 | C#2:7 | G#1:3 G#1:1 G#1:1 G#1:1 G#1:1");
    s.on(taiko).drum(Taiko, 0.80, 0.5, "X.....|o.......");
    s.on(mids).drum(MidDrum, 0.44, 0.5, "......|....x.xx");
    s.on(santur).line(Santur, 0.50, 0, "r:3 G#5:.25 G#5 G#5 G#5 G#5 G#5 G#5 G#5 r:2 | r:7 | r:3 C#6:.25 C#6 C#6 C#6 C#6 C#6 C#6 C#6 r:2 | D#5:.5 F#5 G#5 C6 D#6:5");
    s.on(chords).line(Strings, 0.44, 2, "G#3+C#4+E4:7 | G#3+C4+D#4:7");
    s.on(air).swell_out(0.62);

    parts::fight::edge(&mut s, "C#5 | %", 2, 0.5).line(Tremolo, 0.50, 0, "G#5+C#6:14 |");
    parts::fight::heart(&mut s, 0.5, "X.x.....X.x...");
    parts::fight::ache(&mut s, "C#5 | % | % | %", 4, 0.6).line(Choir, 0.50, 0, "C#3+G#3:28 | | |").line(Strings, 0.44, 0, "C#2:28 | | |");
    s
}

fn boss() -> Piece {
    let (high, mid) = (below("C#5"), below("C#4"));
    let mut s = Piece::new(Music::Boss, 408.0, 12, "C#m");
    s.db = -2.5;
    s.loops = vec![(0, 24), (24, 48), (48, 72)];
    let ostinato = s.layer(Layer::new("ostinato", -5.0).pan(-0.2).hall(0.3));
    let bass = s.layer(Layer::new("bass", -5.0).rate(Low).hall(0.15));
    let wings = s.layer(Layer::new("wings", -2.0).rate(Low).hall(0.3));
    let mids = s.layer(Layer::new("mids", -6.0).pan(-0.1).hall(0.3).fade(Wounded, 1.3, 0.6));
    let highs = s.layer(Layer::new("highs", -10.0).rate(High).pan(0.3).hall(0.2).fade(Wounded, 1.2, 0.5));
    let air = s.layer(Layer::new("air", -7.0).rate(High).pan(0.1).hall(0.35));
    let feathers = s.layer(Layer::new("feathers", -4.0).cell(2).pan(0.35).hall(0.4).fade(Wounded, 1.3, 0.6));
    let brass = s.layer(Layer::new("brass", -1.0).rate(Low).cell(2).pan(0.2).hall(0.4).fade(Wounded, 1.3, 0.5));
    let strings = s.layer(Layer::new("strings", 0.0).cell(4).pan(-0.15).wide(0.5).hall(0.4).fade(Wounded, 1.2, 0.5).melody());
    let choir = s.layer(Layer::new("choir", -3.0).rate(Low).cell(2).wide(0.8).hall(0.6));
    let bells = s.layer(Layer::new("bells", -8.0).rate(Low).pan(0.2).hall(0.7));

    // Feathers. The lament of the bird is the tune of the port upside down; under it, wings that beat twice in a bar.
    let lament = "5:4 4:2 3:6 | 1:4 3:2 4:6 | 6:4 5:2 4:2 1:4 | 3:9 r:3 | 2:4 3:2 4:2 7:4 | 8:4 5:2 3:6 | 5:4 7:2 6:2 4:4 | 5:9 r:3";
    let beat = "0! . 0 2 . 0 3! . 0 2 . 0";
    let (wing, flap) = ("X..x.xX..o.x", "x..ox.x..oxx");
    let fan = "r:6 E6:.5 D#6 C#6 B5 A5 G#5 F#5 E5 D#5 C#5 B4 G#4";
    s.section("feathers", "C#m | A6 | F#m | C#m/G# | B | C#m7 | F#m9 | G#7");
    s.on(air).hit(Cymbal, 0.60, 0.0).hit(Gong, 0.50, 0.0);
    s.on(strings).line(Strings, 0.82, 0, &mid.sing(lament));
    s.on(ostinato).arp(Spiccato, 0.64, "C#3", 1.0, beat);
    s.on(bass).arp(Bass, 0.72, "G#1", 1.0, "0! . . 0 . 0 0! . . . . 0");
    s.on(wings).drum(Taiko, 0.95, 1.0, wing);
    s.on(mids).drum(MidDrum, 0.50, 1.0, "...x.....x.x");
    s.on(choir).pad(Choir, 0.38, 3, "G#3");
    s.on(feathers).line(Santur, 0.58, 0, &again(&format!("r:12 | {fan}"), 4));
    s.on(bells).line(Bell, 0.50, 0, "C#4:12 | r:12 | r:12 | r:12 | r:12 | r:12 | r:12 | G#3:12");

    s.section("gale", "C#m | A6 | F#m | C#m/G# | B | C#m7 | F#m9 | G#7");
    s.on(air).hit(Cymbal, 0.50, 0.0).swell_out(0.55);
    s.on(strings).line(Strings, 0.84, 0, &high.sing(lament));
    s.on(brass).line(Horn, 0.72, 0, "G#3:6 C#4:6 | C#4:6 E4:6 | A3:6 C#4:6 | E4:6 G#3:6 | F#3:6 B3:6 | B3:6 G#3:6 | A3:6 C#4:6 | C4:6 D#4:6");
    s.on(ostinato).arp(Spiccato, 0.64, "C#3", 1.0, beat);
    s.on(bass).arp(Bass, 0.72, "G#1", 1.0, "0! . . 0 . 0 0! . . . . 0");
    s.on(wings).drum(Taiko, 0.95, 1.0, wing);
    s.on(mids).drum(MidDrum, 0.54, 1.0, "...x.....x.x");
    s.on(highs).drum(HighDrum, 0.40, 1.0, "x.ox.ox.ox.o");
    s.on(choir).pad(Choir, 0.40, 3, "G#3");
    s.on(feathers).line(Santur, 0.58, 0, &again(&format!("r:12 | {fan}"), 4));

    // It cries and dives: a fourth up, a long fall.
    s.section("cry", "A | B | C#m | % | Dmaj7 | % | G#7sus4 | G#7");
    s.on(air).hit(Cymbal, 0.50, 0.0).swell_out(0.62);
    s.on(strings).line(
        Strings,
        0.86,
        0,
        "E5:1 A5:5 C#6:6 | B5:4 A5:2 F#5:6 | G#5:1 C#6:8 B5:3 | G#5:4 F#5:2 E5:6 | F#5:1 A5:5 D6:6 | C#6:4 A5:2 F#5:6 | G#5:1 C#6:5 D#6:6 | C6:9 r:3",
    );
    s.on(feathers).line(Fiddle, 0.74, 0, "r:12 | r:12 | r:6 G#5:.5 C#6:5.5 | r:12 | r:12 | r:12 | r:6 D#6:.5 G#6:5.5 | r:12").line(Santur, 0.58, 3, fan).line(Santur, 0.58, 5, fan);
    s.on(brass).line(Brass, 0.72, 0, "A2+E3+C#4:3 r:9 | B2+F#3+D#4:3 r:9 | C#3+G#3+E4:3 r:9 | r:6 C#3+G#3+E4:3 r:3 | D3+A3+F#4:3 r:9 | r:6 D3+A3+F#4:3 r:3 | C#3+G#3+D#4:6 r:6 | C3+G#3+D#4:9 r:3");
    s.on(ostinato).arp(Spiccato, 0.64, "C#3", 1.0, beat);
    s.on(bass).arp(Bass, 0.74, "G#1", 1.0, "0! . . 0 . 0 0! . . 0 . 0");
    s.on(wings).drum(Taiko, 0.98, 1.0, "X..x.xX..x.x");
    s.on(mids).drum(MidDrum, 0.58, 1.0, flap);
    s.on(highs).drum(HighDrum, 0.42, 1.0, "x.ox.ox.ox.o");
    s.on(choir).pad(Choir, 0.44, 3, "G#3");

    // Thunder. The bar breaks into 3+3+2+2+2, and a chant leans on D against C sharp.
    let bolt = "0! . 0 0! . 0 0! 0 1! 0 2! 0";
    let chant = "C#5:3 C#5:3 E5:2 D#5:2 C#5:2 | G#4:6 r:6 | D5:3 D5:3 F#5:2 E5:2 D5:2 | A4:6 r:6 | C#5:3 F#5:3 A5:2 G#5:2 F#5:2 | E5:6 C#5:6 | D#5:3 D#5:3 F#5:2 E5:2 C#5:2 | C5:6 D#5:6";
    let growl = "C#3+G#3:3 C#3+G#3:3 E3+G#3:2 D#3+G#3:2 C#3+G#3:2 | r:6 G#2:2 B2:2 C#3:2 | D3+A3:3 D3+A3:3 F#3+A3:2 E3+A3:2 D3+A3:2 | r:6 A2:2 C#3:2 D3:2
        | F#2+C#3:3 A2+C#3:3 C#3+F#3:2 C#3:2 A2:2 | A2+E3:6 r:6 | G#2+D#3:3 G#2+D#3:3 F#3:2 E3:2 C#3:2 | G#2+C3:6 G#2+D#3:6";
    let storm = "C#m | % | D/C# | % | F#m | A | G#7sus4 | G#7";
    for (name, wild) in [("thunder", false), ("strokes", true)] {
        s.section(name, storm);
        s.on(air).hit(Cymbal, 0.62, 0.0).hit(Gong, 0.45, 48.0).swell_out(0.62);
        s.on(choir).pad(Choir, 0.36, 3, "C#3").line(Choir, 0.88, 0, chant);
        s.on(brass).line(LowBrass, 0.84, 0, growl);
        s.on(ostinato).arp(Spiccato, 0.68, "C#3", 1.0, bolt);
        s.on(bass).arp(Bass, 0.78, "G#1", 1.0, "0! . . 0! . . 0! . 0 . 0 .");
        s.on(wings).drum(Taiko, 1.0, 1.0, "X..X..X.X.Xx");
        s.on(mids).drum(MidDrum, 0.62, 1.0, ".xx.xx.x.x.x");
        s.on(highs).drum(HighDrum, 0.44, 1.0, "xooxooxoxoxo");
        s.on(bells).line(Bell, 0.58, 0, "C#4:12 | r:12 | C#4:12 | r:12 | F#4:12 | r:12 | G#3:12 | r:12");
        if wild {
            s.on(strings).line(
                Strings,
                0.88,
                0,
                "r:6 G#5:2 B5:2 C#6:2 | E6:9 r:3 | r:6 A5:2 C#6:2 D6:2 | F#6:9 r:3 | C#6:4 A5:2 F#5:6 | E6:4 C#6:2 A5:6 | D#6:3 D#6:3 F#6:2 E6:2 C#6:2 | C6:6 D#6:6",
            );
        } else {
            s.on(strings).line(Tremolo, 0.66, 0, "r:12 | G#5+C#6:12 | r:12 | A5+D6:12 | r:12 | A5+C#6:12 | G#5+D#6:12 | G#5+C6:12");
        }
    }
    // Lightning draws its circle, waits, and strikes.
    s.section("lightning", "C#m | G | C#m | G | A | F | G#7sus4 | G#7");
    s.on(air).hit(Cymbal, 0.66, 0.0).hit(Cymbal, 0.60, 24.0).hit(Cymbal, 0.60, 48.0).swell_out(0.66);
    s.on(strings).line(Strings, 0.88, 0, "C#6:3 r:3 G#5:2 E5:2 C#5:2 | B5:3 r:3 G5:2 D5:2 B4:2 | E6:3 r:3 C#6:2 G#5:2 E5:2 | D6:3 r:3 B5:2 G5:2 D5:2 | C#6:3 E6:9 | C6:3 F6:9 | D#6:6 C#6:6 | C6:3 D#6:3 F#6:6");
    s.on(brass).line(
        Brass,
        0.86,
        0,
        "C#3+G#3+E4:3 r:9 | G2+D3+B3:3 r:9 | C#3+G#3+E4:3 r:9 | G2+D3+B3:3 r:9 | A2+E3+C#4:3 A2+E3+C#4:3 r:6 | F2+C3+A3:3 F2+C3+A3:3 r:6 | G#2+D#3+C#4:3 G#2+D#3+C#4:3 G#2+D#3+C#4:2 G#2+D#3+C#4:2 G#2+D#3+C#4:2 | G#2+D#3+C4:12",
    );
    s.on(choir).pad(Choir, 0.60, 4, "G#3");
    s.on(ostinato).arp(Spiccato, 0.68, "C#3", 1.0, "0! 0 0 2! 0 0 3! 0 2! 0 1! 0");
    s.on(bass).arp(Bass, 0.78, "G#1", 1.0, "0! . . 0! . . 0! . 0 . 0 .");
    s.on(wings).drum(Taiko, 1.0, 1.0, "X..X..X.X.Xx");
    s.on(mids).drum(MidDrum, 0.64, 1.0, ".xx.xx.x.x.x");
    s.on(highs).drum(HighDrum, 0.44, 1.0, "xooxooxoxoxo");
    s.on(feathers).line(Santur, 0.62, 0, &again(&format!("r:12 | {fan}"), 2));

    // The dark. The basses sink step by step, and above them it only grieves.
    let storm_wing = "X.xX.xX.xXxx";
    s.section("dark", "C#m | C#m/B | A#m7b5 | Amaj7 | C#m/G# | F#m7 | Dmaj7 | G#7");
    s.on(air).hit(Cymbal, 0.70, 0.0).hit(Gong, 0.60, 0.0).swell_out(0.70);
    s.on(strings).line(
        Strings,
        0.90,
        0,
        "C#6:9 B5:3 | G#5:9 A5:3 | C#6:6 E6:6 | C#6:6 G#5:6 | E5:4 F#5:2 G#5:6 | A5:4 B5:2 C#6:6 | D6:6 C#6:3 A5:3 | C6:6 D#6:6",
    );
    s.on(choir).pad(Choir, 0.58, 4, "G#3");
    s.on(brass).line(LowBrass, 0.86, 0, "C#3:6 C#3:3 C#3:3 | B2:6 B2:3 B2:3 | A#2:6 A#2:3 A#2:3 | A2:6 A2:3 A2:3 | G#2:6 G#2:3 G#2:3 | F#2:6 F#2:3 F#2:3 | D2+D3:6 D2+D3:3 D2+D3:3 | G#2+C3:6 G#2+D#3:6");
    s.on(ostinato).arp(Spiccato, 0.66, "C#3", 1.0, "0! 1 2 3! 2 1 0! 1 2 3! 2 1");
    s.on(bass).arp(Bass, 0.80, "G#1", 1.0, "0! 0 0 0! 0 0 0! 0 0 0! 0 0");
    s.on(wings).drum(Taiko, 1.0, 1.0, storm_wing);
    s.on(mids).drum(MidDrum, 0.62, 1.0, flap);
    s.on(highs).drum(HighDrum, 0.44, 1.0, "xooxooxooxxx");

    // One bond after the other gives way: the tune of the port, upright again.
    let rise = "1:4 2:2 3:6 | 5:4 3:2 2:6 | 0:4 1:2 2:3 5:3 | 3:9 r:3 | 4:4 3:2 2:3 -1:3 | -2:4 1:2 3:6 | 3:4 4:2 5:3 6:3 | 5:6 7:6";
    let soar = "3:4 4:2 5:6 | 6:4 5:2 4:6 | 7:4 5:2 2:6 | 3:9 r:3 | 6:4 5:2 3:6 | 7:4 6:2 5:6 | 8:6 6:3 5:3 | 3:4 2:2 3:6";
    for (name, chords, tune) in [
        ("bonds", "Emaj7 | B/E | B/D# | C#m7 | F#/A# | E/G# | Amaj7 | B", rise),
        ("free", "Emaj7 | F#/E | B/D# | C#m7 | Amaj7 | B | C#m | G#7", soar),
    ] {
        s.section(name, chords);
        s.on(air).hit(Cymbal, 0.70, 0.0).swell_out(0.66);
        s.on(strings).line(Strings, 0.90, 0, &above("E5").sing(tune));
        s.on(brass).line(Brass, 0.84, 0, &above("E4").sing(tune));
        s.on(choir).pad(Choir, 0.56, 4, "G#3");
        s.on(feathers).arp(Santur, 0.50, "E4", 1.0, "0 1 2 3 4 5 6 5 4 3 2 1");
        s.on(ostinato).arp(Spiccato, 0.64, "C#3", 1.0, beat);
        s.on(bass).arp(Bass, 0.78, "G#1", 1.0, "0! . 0 0 . 0 0! . 0 0 . 0");
        s.on(wings).drum(Taiko, 1.0, 1.0, storm_wing);
        s.on(mids).drum(MidDrum, 0.60, 1.0, flap);
        s.on(highs).drum(HighDrum, 0.42, 1.0, "x.ox.ox.oxoo");
    }

    s.free("C#5 | %");
    let heart = s.layer(Layer::new("heart", -6.0).rate(Low).hall(0.1).fade(Wounded, 0.35, 0.70));
    s.on(heart).drum(Heart, 0.9, 1.0, "X.x.........");
    s
}

/// A line as often as it takes.
fn again(line: &str, times: usize) -> String {
    vec![line; times].join(" | ")
}
