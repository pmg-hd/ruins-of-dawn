//! The sky in pieces: variations on the tune of Marenza, which lies somewhere below the clouds.
//!
//! - Explore (E lydian, 7/4 in threes and fours): its bars have a beat too many, so the tune floats. An air for hammered dulcimer or
//!   long-necked lute, a double in quavers, its reflection upside down in C sharp minor, seven planets that only turn, and a look down at
//!   the port in G major.
//! - Temple (C sharp minor, the same pulse): glass, clockwork, and organ pipes that play the tune at half speed.
//! - Combat (C sharp minor, 7/4, half as fast again): the motif in a single breath of wind; its major form opens the clouds.
//! - Boss (C sharp minor, 12/8): the Simurgh, whose lament is the reflection. Feathers over the beat of wings; thunder, which breaks the bar
//!   into 3+3+2+2+2; the dark, out of which the tune rises in E when the bonds give way.
//!
//! E lydian and C sharp dorian are the same notes, so the cues of both calm pieces are in C sharp minor.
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
/// A line as often as it takes.
fn again(line: &str, times: usize) -> String {
    vec![line; times].join(" | ")
}

/// Under the tune the bass comes down a scale and climbs back at the end.
const SKY: &str = "Emaj7 | B/E | B/D# | C#m7 | F#/A# | Emaj7/G# | Amaj7 | Emaj7";

/// Thin air: the same few chords outside and under the dome.
fn haze(s: &mut Piece, lowest: &str) {
    s.pad(Pad, 0.42, 3, lowest);
}
fn strum(s: &mut Piece) {
    s.arp(Saz, 0.44, "B2", 0.5, "0 . 1 2 . 1 | 3 . 2 1 . 2 1 .");
}

fn explore() -> Piece {
    let air = "1:2 2:1 3:4 | 5:2 3:1 2:4 | 0:2 1:1 2:2 5:2 | 3:4 r:3 | 4:2 3:1 2:2 -1:2 | -2:2 1:1 3:4 | 1:2 -1:1 0:2 2:2 | 1:4 r:3";
    let (high, mid) = (above("E5"), above("E4"));
    let mut s = Piece::new(Music::Explore, 108.0, 7, "C#m");
    s.entries = vec![0, 20];
    let bed = s.layer(parts::calm(Layer::new("bed", -9.0).rest().rate(Low).wide(0.8).hall(0.55)).fade(Peril, 1.5, 0.2));
    let orbit = s.layer(parts::calm(Layer::new("orbit", -9.0).rest().rate(Low).cell(2).pan(0.35).hall(0.7)).fade(Peril, 0.7, 0.3));
    let santur = s.layer(parts::calm(Layer::new("santur", 0.0).cell(4).pan(0.1).hall(0.45)).fade(Peril, 0.7, 0.3).pass(0, 2).melody());
    let saz = s.layer(parts::calm(Layer::new("saz", -1.0).rate(Low).cell(4).pan(-0.1).hall(0.4)).fade(Peril, 0.7, 0.3).pass(1, 2).melody());
    let pool = s.layer(parts::calm(Layer::new("pool", 0.0).rate(Low).cell(4).pan(-0.15).hall(0.8)).fade(Peril, 0.7, 0.3).melody());
    let double = s.layer(
        parts::calm(Layer::new("double", -1.0).rate(Low).cell(4).pan(-0.1).hall(0.35)).fade(Motion, 0.10, 0.35).fade(Peril, 0.7, 0.3).pass(0, 2).melody(),
    );
    let strings = s.layer(
        parts::calm(Layer::new("strings", 0.0).rate(Low).cell(4).pan(0.1).wide(0.5).hall(0.5)).fade(Motion, 0.05, 0.30).fade(Peril, 0.7, 0.3).melody(),
    );
    let horn = s.layer(parts::calm(Layer::new("horn", -6.0).rate(Low).cell(4).pan(0.2).hall(0.6)).fade(Motion, 0.10, 0.40).fade(Peril, 0.7, 0.3));
    let lute = s.layer(parts::calm(Layer::new("strum", -9.0).rate(Low).pan(-0.4).hall(0.35)).fade(Motion, 0.15, 0.45).fade(Peril, 0.7, 0.3));
    let bass = s.layer(parts::calm(Layer::new("bass", -8.0).rate(Low).hall(0.2)).fade(Motion, 0.20, 0.55).fade(Peril, 0.8, 0.4));
    let skins = s.layer(parts::calm(Layer::new("skins", -9.0).rate(Low).hall(0.3)).fade(Motion, 0.35, 0.70).fade(Peril, 0.6, 0.2));
    let gears = s.layer(parts::calm(Layer::new("gears", -14.0).rate(High).pan(0.35).hall(0.2)).fade(Motion, 0.55, 0.90).fade(Peril, 0.6, 0.2));
    let wind = s.layer(parts::calm(Layer::new("wind", -9.0).pan(-0.2).wide(0.3).hall(0.35)).fade(Motion, 0.65, 0.95).fade(Peril, 0.6, 0.2));

    // A wheel of E, B and F sharp, which belong to every chord up here.
    let wheel = "E4:.5 r:.5 B3:.5 F#4:.5 r:.5 B3:.5 E4:.5 r:.5 F#4:.5 r:.5 B3:.5 r:.5 F#4:.5 B3:.5";
    let company = |s: &mut Piece, lowest: &str| {
        let bars = s.sections.last().map_or(0, |l| l.2) as usize;
        haze(s.on(bed), lowest);
        s.on(bass).arp(Pizzicato, 0.46, "G#2", 1.0, "0 . . 2 . 0 .");
        s.on(skins).drum(FrameDrum, 0.50, 0.5, "x..t..|x.t.x.t.");
        s.on(gears).drum(Rim, 0.34, 0.5, "o..o..|o.o.x.o.");
        s.on(wind).line(Spiccato, 0.44, 0, &again(wheel, bars)).drum(Taiko, 0.36, 1.0, "x..|x.o.");
    };

    s.section("clouds", "Emaj7 | % | F#/E | Emaj7");
    haze(s.on(bed), "B3");
    s.on(orbit).line(Flageolet, 0.52, 0, "r:3 B5:4 | r:5 E6:2 | r:3 C#6:4 | r:5 B5:2");
    s.on(bass).arp(Pizzicato, 0.42, "E2", 1.0, "0 . . . . . .");

    // The tune of the port with time to spare.
    s.section("air", SKY);
    company(&mut s, "B3");
    strum(s.on(lute));
    s.on(santur).line(Santur, 0.62, 0, &high.sing(air));
    s.on(saz).line(
        Saz,
        0.56,
        0,
        &mid.sing("1:2 2:1 3:3 2:.5 3:.5 | 5:2 3:1 2:4 | 0:2 1:1 2:2 5:1 4:1 | 3:4 r:3 | 4:2 3:1 2:2 -1:2 | -2:2 1:1 3:3 2:.5 1:.5 | 1:2 -1:1 0:2 2:2 | 1:4 r:3"),
    );
    let glint = "r:7 | r:4 B5:1 D#6:2";
    s.on(orbit).line(Flageolet, 0.44, 2, glint).line(Flageolet, 0.44, 6, glint);

    // The same bars in quavers. Every other time the lute sits it out, and only the company is left.
    s.section("double", SKY);
    company(&mut s, "B3");
    strum(s.on(lute));
    s.on(double).line(
        Saz,
        0.62,
        0,
        &mid.sing(
            "1:.5 0 1 2 3 2 3:2 5:.5 4 3 4 | 5:.5 6 5 4 3 4 2:2 3:.5 2 1 2 | 0:.5 -1 0 1 2 1 2:1 5:1 4:.5 5 6 5 | 3:4 r:3
            | 4:.5 5 4 3 2 3 2:1 -1:1 0:.5 1 2 0 | -2:1 1:1 2:1 3:2 5:2 | 6:.5 5 3 1 -1 1 0:2 2:1 0:1 | 1:4 r:3",
        ),
    );
    s.on(orbit).line(Flageolet, 0.44, 2, glint).line(Flageolet, 0.44, 6, glint);

    // Mirror Pool: every step of the tune goes the other way.
    s.section("mirror", "C#m7 | Amaj7 | F#m | C#m7 | B | C#m7 | F#m | G#sus4");
    haze(s.on(bed), "B3");
    s.on(pool).line(
        Flageolet,
        0.66,
        0,
        &below("C#5").sing("5:2 4:1 3:4 | 1:2 3:1 4:4 | 6:2 5:1 4:2 1:2 | 3:4 r:3 | 2:2 3:1 4:2 7:2 | 8:2 5:1 3:4 | 5:2 7:1 6:2 4:2 | 5:4 r:3"),
    );
    s.on(bass).arp(Pizzicato, 0.44, "G#2", 1.0, "0 . . . . . .");
    s.on(skins).drum(FrameDrum, 0.40, 0.5, "x.....|o...t...");

    // Seven planets, no tune. The horn holds the Dawn motif, one bar for every note.
    s.section("planets", "Emaj7 | F#/A# | C#m7 | Emaj7/G# | Emaj7 | F#/A# | B/D# | B/E");
    company(&mut s, "B3");
    strum(s.on(lute));
    s.on(horn).hairpin(0.8, 1.2).line(Horn, 0.48, 0, "E4:7 | F#4:7 | G#4:7 | B4:7 | G#4:7 | F#4:7 | F#4:5 D#4:2 | B3:7");
    let planets = "B5:3 E6:4 | C#6:3 F#6:4 | B5:3 E6:4 | B5:3 D#6:4";
    s.on(orbit).line(Flageolet, 0.48, 0, &again(planets, 2));

    // A hole in the clouds, and the port in the sun far below.
    s.section("port", "Cmaj7 | D | Bm7 | Em7 | Cmaj7 | Em7 | Cmaj7 | D");
    company(&mut s, "G3");
    s.on(strings).hairpin(0.85, 1.05).line(
        Strings,
        0.70,
        0,
        &Scale::new("G4", "major").sing("1:2 2:1 3:4 | 5:2 3:1 2:4 | 0:2 1:1 2:2 5:2 | 3:4 r:3 | 4:2 5:1 6:2 5:2 | 3:2 5:1 8:4 | 6:2 5:1 3:2 1:2 | 2:4 r:3"),
    );
    s.on(orbit).line(Flageolet, 0.44, 2, "r:7 | r:4 B5:1 D6:2").line(Flageolet, 0.44, 6, "r:7 | r:4 A5:1 D6:2");

    s.section("dusk", "Emaj7 | % | F#/E | Emaj7");
    haze(s.on(bed), "B3");
    s.on(orbit).line(Flageolet, 0.52, 0, "r:3 B5:4 | r:5 E6:2 | r:3 C#6:4 | r:5 B5:2");
    s.on(bass).arp(Pizzicato, 0.42, "E2", 1.0, "0 . . . . . .");
    moods(&mut s, 0.3);
    s
}

/// The layers of the mood, for the open air and for the dome, which answers longer.
fn moods(s: &mut Piece, hall: f32) {
    // Wind over an edge.
    parts::edge(s, "E5 | %", 2, 0.6).line(Tremolo, 0.48, 0, "E6:7 | F#6:7").line(Glass, 0.44, 0, "r:3 F#6:4 | r:3 E6:4");
    parts::heart(s, 0.5, "X.x....X.x....");
    parts::hunted(s, "C#5 | %", 2, hall)
        .line(Spiccato, 0.56, 0, "C#3:.5 C#3 C#3 E3 C#3 B2 C#3 C#3 E3 C#3 D3 C#3 B2 C#3 | C#3:.5 C#3 C#3 E3 C#3 B2 C#3 C#3 G#3 E3 D3 C#3 D3 B2")
        .drum(Rim, 0.44, 1.0, "x.ox.oo");
    parts::drone(s, 2, hall + 0.1).line(Strings, 0.50, 0, "C#2+G#2:14 |").drum(Taiko, 0.38, 1.0, "x..x...|x..x..o");
    parts::chase(s, 2, hall)
        .drum(MidDrum, 0.50, 0.5, "x..x.ox.x.ox.o|x..x.ox.x.oxxx")
        .drum(Taiko, 0.60, 1.0, "X..X...")
        .line(Santur, 0.60, 0, "r:3 C#6:.25 B5 A5 G#5 F#5 E5 D5 C#5 r:2 | r:3 E6:.25 C#6 B5 A5 G#5 F#5 E5 D5 r:2")
        .line(Horn, 0.58, 0, "G#3:3 A3:4 | G#3:3 B3:2 A3:2");

    parts::glow(s, "E5 | % | % | %", 4)
        .line(Chime, 0.44, 0, "E6:1 B6 r E7:4 | r:3 B6:1 F#6 B6:2 | E6:1 B6 r F#7:4 | r:3 E7:1 B6:3")
        .line(Santur, 0.34, 0, "r:3 E5:.5 B5 E6 B5 E5 B5 E6 B5 | r:7 | r:3 F#5:.5 B5 F#6 B5 F#5 B5 F#6 B5 | r:7");
    parts::voices(s, 2).line(Choir, 0.36, 0, "F#4:14 | | F#4+F#5:14 |");
    parts::ache(s, "C#m | Amaj7/C# | F#m/C# | G#sus4", 4, hall + 0.25)
        .arp(Strings, 0.38, "G#2", 7.0, "0")
        .line(Fiddle, 0.56, 0, &below("C#4").sing("5:2 4:1 3:4 | 1:2 0:1 -1:4 | 4:2 3:1 1:4 | 2:4 1:3"));
}

fn temple() -> Piece {
    let (high, mid) = (below("C#5"), below("C#4"));
    let mut s = Piece::new(Music::Temple, 108.0, 7, "C#m");
    s.entries = vec![0, 12];
    let bed = s.layer(parts::calm(Layer::new("bed", -9.0).rest().rate(Low).wide(0.6).hall(0.7)).fade(Peril, 1.5, 0.2));
    let gears = s.layer(parts::calm(Layer::new("gears", -8.0).rest().rate(Low).cell(2).pan(0.35).hall(0.6)).fade(Peril, 0.8, 0.4));
    let glass = s.layer(parts::calm(Layer::new("glass", 0.0).rate(Low).cell(4).pan(0.1).hall(0.65)).fade(Peril, 0.8, 0.4).melody());
    let pipes = s.layer(parts::calm(Layer::new("pipes", -1.0).rate(Low).cell(2).pan(-0.15).hall(0.7)).fade(Peril, 0.8, 0.4).melody());
    let santur = s.layer(parts::calm(Layer::new("santur", -1.0).rate(Low).cell(4).pan(0.15).hall(0.6)).fade(Peril, 0.8, 0.4).melody());
    let lute = s.layer(parts::calm(Layer::new("strum", -10.0).rate(Low).pan(-0.4).hall(0.5)).fade(Motion, 0.35, 0.70).fade(Peril, 0.8, 0.4));
    let bass = s.layer(parts::calm(Layer::new("bass", -7.0).rate(Low).hall(0.3)).fade(Motion, 0.20, 0.50));
    let ticks = s.layer(parts::calm(Layer::new("ticks", -11.0).pan(0.2).hall(0.5)).fade(Motion, 0.10, 0.45).fade(Peril, 0.7, 0.3));
    let choir = s.layer(parts::calm(Layer::new("choir", -7.0).rate(Low).wide(0.6).hall(0.7)).fade(Motion, 0.20, 0.55).fade(Peril, 0.8, 0.4));
    let tread = s.layer(parts::calm(Layer::new("tread", -9.0).rate(Low).hall(0.5)).fade(Motion, 0.50, 0.85).fade(Peril, 0.7, 0.3));

    let (tick, step) = ("t..o..|t..o...o", "x.....|o.......");
    // One wheel turns in threes, the other in fours, and they meet every second bar.
    let wheels = "G#5:1.5 C#6:1.5 G#5:1.5 E5:1.5 B5:1 | G#5:.5 C#6:1.5 G#5:1.5 E5:1.5 B5:2";

    s.section("works", "C#m7 | % | % | %");
    haze(s.on(bed), "B3");
    s.on(gears).line(Flageolet, 0.46, 0, &again(wheels, 2));
    s.on(bass).arp(Bass, 0.42, "G#1", 1.0, "0 . . . . . .");
    s.on(ticks).drum(Rim, 0.40, 0.5, tick);

    s.section("hours", "C#m7 | Emaj7 | B/D# | Amaj7 | B/D# | C#m7 | Amaj7 | C#m7");
    haze(s.on(bed), "B3");
    s.on(glass).line(
        Glass,
        0.60,
        0,
        &high.sing("1:2 2:1 3:4 | 5:2 3:1 2:4 | 0:2 1:1 2:2 5:2 | 3:4 r:3"),
    );
    s.on(santur).line(Santur, 0.56, 4, &high.sing("4:2 3:1 2:2 -1:2 | -2:2 1:1 3:4 | 1:2 -1:1 0:2 2:2 | 1:4 r:3"));
    s.on(gears).line(Flageolet, 0.44, 2, "r:7 | r:4 E6:1 G#6:2").line(Flageolet, 0.44, 6, "r:7 | r:4 E6:1 G#6:2");
    strum(s.on(lute));
    s.on(bass).arp(Bass, 0.46, "G#1", 1.0, "0 . . 2 . . .");
    s.on(ticks).drum(Rim, 0.40, 0.5, tick);
    s.on(tread).drum(Taiko, 0.38, 0.5, step);

    // The pipes play the tune at half speed, and the little wheel answers at the old one.
    s.section("pipes", "C#m7 | Amaj7 | Emaj7 | B/D# | B/D# | Emaj7 | Amaj7 | B/D#");
    s.on(pipes).line(Organ, 0.50, 0, &mid.sing("1:4 2:3 | 3:7 | 5:4 3:3 | 2:7 | 0:4 1:3 | 2:4 5:3 | 3:7 | 4:4 2:3"));
    s.on(gears).line(Flageolet, 0.50, 0, &high.sing("r:7 | 8:2 9:1 10:4 | r:7 | 7:2 5:1 4:4 | r:7 | 5:2 3:1 2:4 | r:7 | 4:2 2:1 0:4"));
    strum(s.on(lute));
    s.on(bass).arp(Bass, 0.46, "G#1", 1.0, "0 . . 2 . . .");
    s.on(ticks).drum(Rim, 0.40, 0.5, tick);
    s.on(tread).drum(Taiko, 0.38, 0.5, step);

    // The dark hall: the works stand still.
    s.section("shade", "C#m7 | % | Dmaj7/C# | % | C#m7 | % | Dmaj7/C# | %");
    haze(s.on(bed), "B3");
    s.on(santur).line(Santur, 0.40, 0, &again("r:7 | r:2 G#5:1 E5:4 | r:7 | r:2 A5:1 F#5:4", 2));
    s.on(bass).arp(Bass, 0.42, "G#1", 1.0, "0 . . . . . .");
    s.on(ticks).drum(Rim, 0.36, 0.5, "t.............");
    s.on(tread).drum(Taiko, 0.40, 0.5, "x.............");

    // The dome lights up in A, with the tune in major.
    s.section("stars", "Amaj7 | Emaj7 | Emaj7 | Amaj7 | B/D# | Amaj7 | Amaj7 | C#m7");
    haze(s.on(bed), "B3");
    s.on(santur).line(
        Santur,
        0.58,
        0,
        &above("A4").sing("1:2 2:1 3:4 | 5:2 3:1 2:4 | 0:2 1:1 2:2 5:2 | 3:4 r:3 | 4:2 3:1 2:2 -1:2 | -2:2 1:1 3:4 | 1:2 -1:1 0:2 4:2 | 3:4 r:3"),
    );
    s.on(gears).line(Flageolet, 0.44, 2, "r:7 | r:4 E6:1 G#6:2").line(Flageolet, 0.44, 6, "r:7 | r:4 E6:1 G#6:2");
    s.on(choir).pad(Choir, 0.36, 3, "G#3");
    strum(s.on(lute));
    s.on(bass).arp(Bass, 0.46, "G#1", 1.0, "0 . . 2 . . .");
    s.on(ticks).drum(Rim, 0.40, 0.5, tick);
    s.on(tread).drum(Taiko, 0.38, 0.5, step);

    s.section("still", "C#m7 | % | % | %");
    haze(s.on(bed), "B3");
    s.on(gears).line(Flageolet, 0.46, 0, &again(wheels, 2));
    s.on(bass).arp(Bass, 0.42, "G#1", 1.0, "0 . . . . . .");
    moods(&mut s, 0.45);
    s
}

fn combat() -> Piece {
    let (high, mid) = (below("C#5"), below("C#4"));
    let mut s = Piece::new(Music::Combat, 162.0, 7, "C#m");
    s.loops = vec![(4, 32)];
    let ostinato = s.layer(Layer::new("ostinato", -4.0).rate(Low).pan(-0.2).hall(0.25));
    let bass = s.layer(Layer::new("bass", -6.5).rate(Low).hall(0.1));
    let taiko = s.layer(Layer::new("taiko", -3.5).rate(Low).hall(0.2).fade(Danger, -0.4, 0.30));
    let mids = s.layer(Layer::new("mids", -5.0).pan(-0.1).hall(0.22).fade(Danger, 0.10, 0.40).fade(Wounded, 1.3, 0.6));
    let highs = s.layer(Layer::new("highs", -10.0).rate(High).pan(0.3).hall(0.15).fade(Danger, 0.30, 0.60).fade(Wounded, 1.2, 0.5));
    let air = s.layer(Layer::new("air", -8.0).rate(High).pan(0.15).hall(0.25).fade(Danger, 0.05, 0.40));
    let strings = s.layer(Layer::new("strings", 0.0).rate(Low).cell(4).pan(-0.2).wide(0.5).hall(0.35).fade(Danger, -0.2, 0.35).fade(Wounded, 1.2, 0.5).melody());
    let santur = s.layer(Layer::new("santur", -4.0).cell(2).pan(0.35).hall(0.35).fade(Danger, 0.10, 0.40).fade(Wounded, 1.2, 0.5));
    let horns = s.layer(Layer::new("horns", -1.0).rate(Low).cell(4).pan(0.25).hall(0.35).fade(Danger, 0.15, 0.45).fade(Wounded, 1.1, 0.5).melody());
    let chords = s.layer(Layer::new("chords", -9.0).rate(Low).wide(0.8).hall(0.4).fade(Danger, -0.4, 0.3));
    let choir = s.layer(Layer::new("choir", -6.0).rate(Low).wide(0.8).hall(0.5).fade(Danger, 0.60, 0.90));
    let stabs = s.layer(Layer::new("stabs", -4.0).rate(Low).pan(0.1).hall(0.3).fade(Danger, 0.65, 0.90));

    let drive = |s: &mut Piece, taiko_beat: &str, mid_beat: &str| {
        s.on(ostinato).arp(Spiccato, 0.64, "C#3", 0.5, "0! . 0 2! . 0 | 3! 0 2 0 4! 0 2 0");
        s.on(bass).arp(Bass, 0.70, "G#1", 0.5, "0! . . 0 . . | 0! . 0 . 0 . 0 .");
        s.on(taiko).drum(Taiko, 0.90, 0.5, taiko_beat);
        s.on(mids).drum(MidDrum, 0.58, 0.5, mid_beat);
        s.on(highs).drum(HighDrum, 0.42, 0.5, "x.ox.o|xoxoxoxx");
        s.on(chords).pad(Strings, 0.40, 3, "G#3");
    };
    let (gallop, push) = (("X..x..|X.x.X.xx", "...x..|..x...x."), ("X.xX.x|X.x.X.x.", "..x..x|...x..xx"));

    s.section("gust", "C#m | % | A | B");
    s.on(air).hit(Cymbal, 0.60, 0.0);
    drive(&mut s, gallop.0, gallop.1);
    s.on(stabs).line(Brass, 0.70, 0, "C#3+G#3+C#4:.75 r:6.25 | r:7 | A2+E3+C#4:.75 r:6.25 | B2+F#3+D#4:.75 r:6.25");

    // The motif in one breath, then a long note. The dulcimer shivers, and falls.
    let shiver = "r:7 | r:3 G#5:.25 G#5 G#5 G#5 G#5 G#5 G#5 G#5 G#5 G#5 G#5 G#5 G#5 G#5 G#5 G#5";
    let fall = "r:7 | r:3 E6:.25 D#6 C#6 B5 A5 G#5 F#5 E5 D#5 C#5 B4 G#4 r:1";
    s.section("wings", "C#m | E | A | G#7 | C#m | % | B | G#7");
    drive(&mut s, gallop.0, gallop.1);
    s.on(strings).line(
        Strings,
        0.80,
        0,
        &high.sing(
            "1:1.5 2:.5 3:1 5:2 3:1 2:1 | 0:1.5 1:.5 3:1 5:4 | 6:1.5 5:.5 4:1 3:2 4:1 5:1 | 2:4 r:1 5:.5 6:.5 5:1
            | 1:1.5 2:.5 3:1 5:2 3:1 2:1 | 3:1.5 4:.5 5:1 8:4 | 7:1.5 6:.5 5:1 4:2 6:1 5:1 | 5:4 r:3",
        ),
    );
    s.on(santur).line(Santur, 0.54, 0, &again(&format!("{shiver} | {fall}"), 2));
    s.on(stabs).line(Brass, 0.72, 0, "C#3+G#3+C#4:.75 r:6.25 | r:7 | A2+E3+C#4:.75 r:6.25 | G#2+D#3+C4:.75 r:6.25 | C#3+G#3+C#4:.75 r:6.25 | r:7 | B2+F#3+D#4:.75 r:6.25 | G#2+D#3+C4:.75 r:6.25");
    s.on(air).swell_out(0.62);

    // Hawks: they dive in turns.
    s.section("hawks", "F#m | % | C#m | % | D | % | G#7 | %");
    s.on(air).hit(Cymbal, 0.48, 0.0).swell_out(0.62);
    drive(&mut s, push.0, push.1);
    s.on(strings).line(
        Strings,
        0.78,
        0,
        "C#6:.5 B5 A5 G#5 F#5 G#5 A5:4 | r:3 A5:.5 B5 C#6 A5 F#5:2 | C#6:.5 B5 A5 G#5 F#5 E5 G#5:4 | r:3 G#5:.5 A5 B5 G#5 E5:2
        | D6:.5 C#6 B5 A5 G#5 F#5 A5:4 | r:3 F#5:.5 G#5 A5 C#6 D6:2 | C#6:3 D#6:4 | C6:3 G#5:4",
    );
    s.on(santur).line(Santur, 0.54, 0, &again(fall, 4));
    s.on(stabs).line(Brass, 0.72, 0, "F#2+C#3+A3:.75 r:6.25 | r:7 | C#3+G#3+C#4:.75 r:6.25 | r:7 | D3+A3+F#4:.75 r:6.25 | r:7 | G#2+D#3+C4:.75 r:6.25 | G#2+D#3+C4:.75 r:6.25");

    // For eight bars the sky opens.
    s.section("clearing", "E | B | % | C#m | F#/A# | E | A | C#m");
    s.on(air).hit(Cymbal, 0.60, 0.0).hit(Cymbal, 0.45, 28.0);
    drive(&mut s, gallop.0, gallop.1);
    s.on(horns).line(
        Horn,
        0.88,
        0,
        &above("E4").sing("1:2 2:1 3:4 | 5:2 3:1 2:4 | 0:2 1:1 2:2 5:2 | 3:5 1:1 2:1 | 4:2 3:1 2:2 4:2 | 5:2 6:1 8:4 | 6:2 5:1 3:2 4:2 | 3:4 r:3"),
    );
    s.on(choir).pad(Choir, 0.50, 3, "B3");
    s.on(santur).line(Santur, 0.50, 0, &again("r:3 E5:.5 G#5 B5 E6 B5 G#5 E5 B4 | r:3 D#5:.5 F#5 B5 D#6 B5 F#5 D#5 B4", 1)).line(Santur, 0.50, 6, fall);

    // The eye of the storm.
    s.section("eye", "C#5 | % | C#m | G#7");
    s.on(ostinato).arp(Spiccato, 0.50, "C#3", 0.5, "0! . . 0 . . | 0! . . . 0 . . .");
    s.on(bass).line(Bass, 0.66, 0, "C#2:7 | r:7 | C#2:7 | G#1:3 G#1:1 G#1:1 G#1:1 G#1:1");
    s.on(taiko).drum(Taiko, 0.80, 0.5, "X.....|o.......");
    s.on(mids).drum(MidDrum, 0.44, 0.5, "......|....x.xx");
    s.on(santur).line(Santur, 0.50, 0, &again(shiver, 2));
    s.on(horns).line(Horn, 0.70, 0, &mid.sing("r:7 | r:7 | r:3 5:4 | 7:3 5:4"));
    s.on(air).swell_out(0.62);

    parts::fight::edge(&mut s, "C#5 | %", 2, 0.5).line(Tremolo, 0.50, 0, "G#5+C#6:14 |");
    parts::fight::heart(&mut s, 0.5, "X.x.....X.x...");
    parts::fight::ache(&mut s, "C#5 | %", 2, 0.6).line(Choir, 0.50, 0, "C#3+G#3:14 |").line(Strings, 0.44, 0, "C#2:14 |");
    s
}

fn boss() -> Piece {
    let high = below("C#5");
    let mut s = Piece::new(Music::Boss, 408.0, 12, "C#m");
    s.db = -2.0;
    s.loops = vec![(0, 16), (16, 32), (32, 56)];
    let ostinato = s.layer(Layer::new("ostinato", -5.0).rate(Low).pan(-0.2).hall(0.3));
    let bass = s.layer(Layer::new("bass", -5.0).rate(Low).hall(0.15));
    let wings = s.layer(Layer::new("wings", -2.0).rate(Low).hall(0.3));
    let mids = s.layer(Layer::new("mids", -6.0).pan(-0.1).hall(0.3).fade(Wounded, 1.3, 0.6));
    let highs = s.layer(Layer::new("highs", -10.0).rate(High).pan(0.3).hall(0.2).fade(Wounded, 1.2, 0.5));
    let air = s.layer(Layer::new("air", -7.0).rate(High).pan(0.1).hall(0.35));
    let feathers = s.layer(Layer::new("feathers", -4.0).cell(2).pan(0.35).hall(0.4).fade(Wounded, 1.3, 0.6));
    let brass = s.layer(Layer::new("brass", -1.0).rate(Low).cell(4).pan(0.2).hall(0.4).fade(Wounded, 1.3, 0.5).melody());
    let low = s.layer(Layer::new("low brass", -3.0).rate(Low).cell(2).pan(0.1).hall(0.3));
    let strings = s.layer(Layer::new("strings", 0.0).rate(Low).cell(4).pan(-0.15).wide(0.5).hall(0.4).fade(Wounded, 1.2, 0.5).melody());
    let choir = s.layer(Layer::new("choir", -4.0).rate(Low).wide(0.8).hall(0.6));
    let bells = s.layer(Layer::new("bells", -8.0).rate(Low).pan(0.2).hall(0.7));

    let beat = "0! . 0 2 . 0 3! . 0 2 . 0";
    let fan = "r:12 | r:6 E6:.5 D#6 C#6 B5 A5 G#5 F#5 E5 D#5 C#5 B4 G#4";

    // Feathers. The lament of the bird is the tune of the port upside down; under it, wings that beat twice in a bar.
    s.section("feathers", "C#m | A | F#m | C#m | B | C#m | F#m | G#7");
    s.on(air).hit(Cymbal, 0.62, 0.0).hit(Gong, 0.50, 0.0).swell_out(0.62);
    s.on(strings).line(
        Strings,
        0.90,
        0,
        &high.sing("5:4 4:2 3:6 | 1:4 3:2 4:6 | 6:4 5:2 4:2 1:4 | 3:9 r:3 | 2:4 3:2 4:2 7:4 | 8:4 5:2 3:6 | 5:4 7:2 6:2 4:4 | 5:9 r:3"),
    );
    s.on(ostinato).arp(Spiccato, 0.64, "C#3", 1.0, beat);
    s.on(bass).arp(Bass, 0.72, "G#1", 1.0, "0! . . 0 . 0 0! . . 0 . 0");
    s.on(wings).drum(Taiko, 0.95, 1.0, "X..x.xX..o.x");
    s.on(mids).drum(MidDrum, 0.50, 1.0, "...x.....x.x");
    s.on(feathers).line(Santur, 0.58, 0, &again(fan, 4));
    s.on(bells).line(Bell, 0.50, 0, "C#4:12 | | | | C#4:12 | | |");

    // It cries and dives: a fourth up, a long fall.
    s.section("cry", "A | B | C#m | % | D | % | G#7 | %");
    s.on(air).hit(Cymbal, 0.62, 0.0).swell_out(0.62);
    s.on(strings).line(
        Strings,
        0.86,
        0,
        "E5:1 A5:5 C#6:6 | B5:4 A5:2 F#5:6 | G#5:1 C#6:8 B5:3 | G#5:4 F#5:2 E5:6 | F#5:1 A5:5 D6:6 | C#6:4 A5:2 F#5:6 | G#5:1 C#6:5 D#6:6 | C6:9 r:3",
    );
    s.on(feathers).line(Santur, 0.58, 2, fan).line(Santur, 0.58, 4, fan).line(Santur, 0.58, 6, fan);
    s.on(low).line(
        LowBrass,
        0.78,
        0,
        "A2:3 r:9 | B2:3 r:9 | C#3:3 r:9 | r:6 C#3:3 G#2:3 | D2+D3:3 r:9 | r:6 D3:3 A2:3 | G#2:6 r:6 | G#2:3 G#2:3 G#2:2 G#2:2 G#2:2",
    );
    s.on(ostinato).arp(Spiccato, 0.64, "C#3", 1.0, beat);
    s.on(bass).arp(Bass, 0.72, "G#1", 1.0, "0! . . 0 . 0 0! . . 0 . 0");
    s.on(wings).drum(Taiko, 0.98, 1.0, "X..x.xX..x.x");
    s.on(mids).drum(MidDrum, 0.58, 1.0, "x..ox.x..oxx");
    s.on(highs).drum(HighDrum, 0.42, 1.0, "x.ox.ox.ox.o");

    // Thunder. The bar breaks into 3+3+2+2+2, and a chant leans on D against C sharp.
    let storm = |s: &mut Piece| {
        s.on(ostinato).arp(Spiccato, 0.68, "C#3", 1.0, "0! . 0 0! . 0 0! 0 1! 0 2! 0");
        s.on(bass).arp(Bass, 0.78, "G#1", 1.0, "0! . . 0! . . 0! . 0 . 0 .");
        s.on(wings).drum(Taiko, 1.0, 1.0, "X..X..X.X.Xx");
        s.on(mids).drum(MidDrum, 0.62, 1.0, ".xx.xx.x.x.x");
        s.on(highs).drum(HighDrum, 0.44, 1.0, "xooxooxoxoxo");
    };
    s.section("thunder", "C#m | % | D/C# | % | F#m | A | G#7 | %");
    storm(&mut s);
    s.on(air).hit(Cymbal, 0.62, 0.0).hit(Gong, 0.50, 48.0).swell_out(0.62);
    s.on(choir).line(
        Choir,
        0.88,
        0,
        "C#4+C#5:3 C#4+C#5:3 E4+E5:2 D#4+D#5:2 C#4+C#5:2 | G#3+G#4:6 r:6 | D4+D5:3 D4+D5:3 F#4+F#5:2 E4+E5:2 D4+D5:2 | A3+A4:6 r:6
        | C#4+C#5:3 F#4+F#5:3 A4+A5:2 G#4+G#5:2 F#4+F#5:2 | E4+E5:6 C#4+C#5:6 | D#4+D#5:3 D#4+D#5:3 F#4+F#5:2 E4+E5:2 D#4+D#5:2 | C4+C5:6 D#4+D#5:6",
    );
    s.on(low).line(
        LowBrass,
        0.84,
        0,
        "C#3:3 C#3:3 E3:2 D#3:2 C#3:2 | r:6 G#2:2 B2:2 C#3:2 | D3:3 D3:3 F#3:2 E3:2 D3:2 | r:6 A2:2 C#3:2 D3:2
        | F#2:3 A2:3 C#3:2 C#3:2 A2:2 | A2:6 r:6 | G#2:3 G#2:3 F#3:2 E3:2 D#3:2 | G#2:6 C3:6",
    );
    s.on(bells).line(Bell, 0.58, 0, "C#4:12 | | C#4:12 | | F#4:12 | | G#3:12 |");

    // Lightning draws its circle, waits, and strikes.
    s.section("lightning", "C#m | G | C#m | G | A | F | G#7 | %");
    storm(&mut s);
    s.on(air).hit(Cymbal, 0.62, 0.0).hit(Cymbal, 0.62, 24.0).hit(Cymbal, 0.62, 48.0).swell_out(0.62);
    s.on(strings).line(
        Strings,
        0.88,
        0,
        "C#6:3 r:3 G#5:2 E5:2 C#5:2 | B5:3 r:3 G5:2 D5:2 B4:2 | E6:3 r:3 C#6:2 G#5:2 E5:2 | D6:3 r:3 B5:2 G5:2 D5:2
        | C#6:3 E6:9 | C6:3 F6:9 | D#6:3 D#6:3 F#6:2 D#6:2 C6:2 | C6:3 D#6:3 F#6:6",
    );
    s.on(low).line(LowBrass, 0.88, 0, &again("C#3:3 r:9 | G2+D3:3 r:9", 2)).line(
        LowBrass,
        0.88,
        4,
        "A2+E3:3 A2+E3:3 r:6 | F2+C3:3 F2+C3:3 r:6 | G#2:3 G#2:3 G#2:2 G#2:2 G#2:2 | G#2+G#3:12",
    );
    s.on(choir).pad(Choir, 0.60, 3, "B3");
    s.on(feathers).line(Santur, 0.62, 0, &again(fan, 2));

    // The dark. The basses sink step by step, and above them it only grieves.
    let dark = |s: &mut Piece| {
        s.on(ostinato).arp(Spiccato, 0.66, "C#3", 1.0, beat);
        s.on(bass).arp(Bass, 0.80, "G#1", 1.0, "0! 0 0 0! 0 0 0! 0 0 0! 0 0");
        s.on(wings).drum(Taiko, 1.0, 1.0, "X.xX.xX.xXxx");
        s.on(mids).drum(MidDrum, 0.62, 1.0, "x..ox.x..oxx");
        s.on(highs).drum(HighDrum, 0.44, 1.0, "xooxooxooxxx");
        s.on(air).hit(Cymbal, 0.62, 0.0).swell_out(0.62);
    };
    s.section("dark", "C#m | C#m/B | A#m7b5 | A | C#m/G# | F#m | D | G#7");
    dark(&mut s);
    s.on(air).hit(Gong, 0.50, 0.0);
    s.on(strings).line(
        Strings,
        0.90,
        0,
        "C#6:9 B5:3 | G#5:9 A5:3 | C#6:6 E6:6 | C#6:6 A5:6 | E5:4 F#5:2 G#5:6 | A5:4 B5:2 C#6:6 | D6:6 C#6:3 A5:3 | C6:6 D#6:6",
    );
    s.on(low).line(LowBrass, 0.86, 0, "C#3:6 C#3:3 C#3:3 | B2:6 B2:3 B2:3 | A#2:6 A#2:3 A#2:3 | A2:6 A2:3 A2:3 | G#2:6 G#2:3 G#2:3 | F#2:6 F#2:3 F#2:3 | D2+D3:6 D2+D3:3 D2+D3:3 | G#2:6 G#2:6");

    // One bond after the other gives way: the tune of the port, upright again, first in the brass, then above everything.
    let rise = "1:4 2:2 3:6 | 5:4 3:2 2:6 | 0:4 1:2 2:3 5:3 | 3:9 r:3 | 4:4 3:2 2:3 -1:3 | -2:4 1:2 3:6 | 3:4 4:2 5:3 6:3 | 5:6 7:6";
    s.section("bonds", "E | B | % | C#m | F#/A# | E | A | B");
    dark(&mut s);
    s.on(choir).pad(Choir, 0.56, 3, "B3");
    s.on(brass).line(Brass, 0.88, 0, &above("E4").sing(rise));
    s.on(feathers).line(Santur, 0.58, 0, &again(fan, 4));
    let soar = "3:4 4:2 5:6 | 7:4 6:2 5:6 | 7:4 8:2 9:6 | 8:9 r:3 | 9:4 8:2 6:6 | 5:4 6:2 8:6 | 8:6 6:3 8:3 | 9:4 7:2 9:6";
    s.section("free", "E | B | % | C#m | F#/A# | E | A | B");
    dark(&mut s);
    s.on(strings).line(Strings, 0.92, 0, &above("E5").sing(soar));
    s.on(choir).pad(Choir, 0.56, 3, "B3");

    s.free("C#5 | %");
    let heart = s.layer(Layer::new("heart", -6.0).rate(Low).hall(0.1).fade(Wounded, 0.35, 0.70));
    s.on(heart).drum(Heart, 0.9, 1.0, "X.x.........");
    s
}
