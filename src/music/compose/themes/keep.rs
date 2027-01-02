//! The castle that turns, and the two houses that share it: two dances over one bass that walks down the spiral stair.
//!
//! - Explore (G dorian, 6/4): the dance of the stag climbs on a recorder to the left, that of the boar stamps down on a lute to the right. The
//!   castle turns, the same phrase is heard from another side, and in the last section both dances go on at once: they fit.
//! - Temple (G minor, slow 3/4): the stag as an air for lute; the boar as a hymn in major when the window is whole.
//! - Combat (G minor, 6/4 twice as fast): a sword dance over the same stair, its bars counted as three pairs or as two threes.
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

/// The bass goes down an octave, and the last step leads back to the top.
const STAIR: &str = "Gm | Dm/F | C/E | Bb/D | Cm9 | Gm/Bb | D/A | D";
/// Where the stag rises the boar falls. Degrees of G dorian.
const STAG: &str = "1:1 3:1 5:1 5:2 4:1 | 2:1 5:1 7:1 7:2 6:1 | 8:2 6:1 4:2 5:1 | 7:2 5:2 3:2 | 4:1 5:1 6b:1 8:2 7:1 | 5:2 8:1 10:3 | 9:2 8:1 7#:2 6:1 | 5:4 r:2";
const BOAR: &str = "8:3 5:2 3:1 | 7:3 5:2 2:1 | 6:2 5:1 6:1 7:1 8:1 | 5:2 3:2 5:2 | 4:3 6b:2 4:1 | 8:3 5:2 3:1 | 5:2 4:1 2:3 | 2:1 3:1 2:1 5:2 r:1";
/// Half a turn of the castle: the phrase returns a major third higher.
const TURN_CHORDS: &str = "Bb | F/A | Gm7 | Ebmaj7 | Bb/F | C/E | Ebmaj7 | D | D | A/C# | Bm7 | Gmaj7 | Ebmaj7 | Cm9 | Am7b5 | D";
/// Notes of four beats across bars of six.
const TURN: &str = "D5:4 F5:4 C5:4 | Bb4:4 D5:4 G5:4 | F5:4 Bb5:2 | G5:3 E5:3 | G5:4 Bb5:2 | A5:6
    | F#5:4 A5:4 E5:4 | D5:4 F#5:4 B5:4 | G5:2 Bb5:2 Eb6:2 | C6:4 Bb5:2 | C6:2 A5:2 Eb5:2 | D5:3 F#5:3";

/// The same bars as often as needed.
fn again(line: &str, times: usize) -> String {
    vec![line; times].join(" | ")
}

pub fn suite() -> Suite {
    Suite::new([explore(), temple(), combat()])
}

fn explore() -> Piece {
    let (high, low) = (Scale::new("G4", "dorian"), Scale::new("G3", "dorian"));
    let mut s = Piece::new(Music::Explore, 126.0, 6, "Gm");
    s.db = 0.0;
    s.entries = vec![0, 8, 48];
    let bed = s.layer(parts::calm(Layer::new("bed", -8.0).rest().rate(Low).wide(0.3).hall(0.45)).fade(Peril, 1.5, 0.2));
    let pipe = s.layer(parts::calm(Layer::new("pipe", -2.0).rate(Low).cell(4).pan(-0.3).hall(0.45)).fade(Peril, 0.7, 0.3).pass(0, 2).melody());
    let horn = s.layer(parts::calm(Layer::new("horn", -2.0).rate(Low).cell(4).pan(-0.3).hall(0.45)).fade(Peril, 0.7, 0.3).pass(1, 2).melody());
    let boar = s.layer(parts::calm(Layer::new("boar", -1.0).rate(Low).cell(4).pan(0.35).hall(0.35)).fade(Peril, 0.7, 0.3).pass(0, 2).melody());
    let reed = s.layer(parts::calm(Layer::new("reed", -2.0).rate(Low).cell(4).pan(0.35).hall(0.4)).fade(Peril, 0.7, 0.3).pass(1, 2).melody());
    let strings = s.layer(parts::calm(Layer::new("strings", -2.0).rate(Low).cell(4).wide(0.5).hall(0.5)).fade(Motion, 0.20, 0.50).fade(Peril, 0.7, 0.3).melody());
    let both = s.layer(parts::calm(Layer::new("both", -2.0).rate(Low).cell(4).pan(-0.35).hall(0.45)).fade(Motion, 0.02, 0.25).fade(Peril, 0.7, 0.3).melody());
    let lute = s.layer(parts::calm(Layer::new("lute", -8.0).rate(Low).pan(0.15).hall(0.3)).fade(Motion, 0.05, 0.40).fade(Peril, 0.7, 0.3));
    let inner = s.layer(parts::calm(Layer::new("inner", -8.0).rate(Low).cell(4).pan(-0.1).wide(0.4).hall(0.5)).fade(Motion, 0.30, 0.60).fade(Peril, 0.7, 0.3));
    let bells = s.layer(parts::calm(Layer::new("bells", -11.0).cell(4).pan(0.45).hall(0.7)).fade(Motion, 0.05, 0.35));
    let rook = s.layer(parts::calm(Layer::new("rook", -9.0).cell(4).pan(0.5).hall(0.3)).fade(Motion, 0.05, 0.30));
    let wheel = s.layer(parts::calm(Layer::new("wheel", -11.0).rate(Low).cell(2).pan(-0.2).hall(0.25)).fade(Motion, 0.20, 0.55).fade(Peril, 0.7, 0.3));
    let bass = s.layer(parts::calm(Layer::new("bass", -7.0).rate(Low).hall(0.2)).fade(Motion, 0.15, 0.50));
    let skins = s.layer(parts::calm(Layer::new("skins", -8.0).cell(2).hall(0.3)).fade(Motion, 0.35, 0.70).fade(Peril, 0.6, 0.2));
    let jingles = s.layer(parts::calm(Layer::new("jingles", -15.0).rate(High).cell(2).pan(0.3).hall(0.2)).fade(Motion, 0.55, 0.90).fade(Peril, 0.6, 0.2));
    let run = s.layer(parts::calm(Layer::new("run", -9.0).pan(-0.25).hall(0.3)).fade(Motion, 0.70, 1.0).fade(Peril, 0.6, 0.2));

    // Two strings of the drone: one stays on D while it can, the other one leans on its neighbours.
    let [home, fifth, sixth, third, dark] = ["D3+G3:6", "D3+A3:6", "E3+G3:6", "D3+F3:6", "Eb3+G3:6"];
    let under = |notes: &[&str]| notes.join(" | ");
    // What a bar of the dance is made of; every second one counts in pairs.
    let drum = "C4:2 C#4:1 E4:1.5 E4:.5 C#4:1 | C4:2 E4:2 C#4:1 C#4:1";
    let shake = "E4:1 r:1 E4:1 E4:1 r:1 E4:1 | E4:2 E4:2 E4:1 E4:1";
    let trot = "0 2 3 1 2 3 | 0 3 2 3 2 3";
    // The rook slides until something stops it.
    let slide = "r:4 G5:.25 A5 Bb5 C6 D6:1";

    s.section("gate", "Gm | % | C/G | % | Gm | % | Cm9/G | %");
    s.on(bed).line(HurdyGurdy, 0.34, 0, "G2+D3:6 | r:6 | G2+G3:6 | r:6 | G2+D3:6 | r:6 | G2+G3:6 | r:6");
    s.on(lute).arp(Lute, 0.44, "G2", 1.0, "0 2 3 4 3 2");
    s.on(bells).line(TubularBell, 0.46, 0, "D4:6 | r:6 | G4:6 | r:6 | D4:6 | r:6 | C5:6 | r:6");
    s.on(rook).line(Pizzicato, 0.50, 3, slide).line(Pizzicato, 0.50, 7, "r:4 D6:.25 C6 Bb5 A5 G5:1").line(Rim, 0.40, 3, "r:5 C4:1").line(Rim, 0.40, 7, "r:5 C4:1");
    s.on(bass).arp(Pizzicato, 0.44, "D2", 1.0, "0 . . 0 . .");
    s.on(wheel).line(HurdyGurdy, 0.78, 0, &again("G3:1 r:2 G3:.5 r:2.5 | G3:1 r:2 G3:.5 r:.5 G3:.5 r:1.5", 4));
    s.on(skins).line(FieldDrum, 0.40, 0, &again("E4:3 E4:3 | E4:2 E4:2 E4:1 E4:1", 4));
    s.on(run).drum(FrameDrum, 0.44, 1.0, "x.ox.o | x.x.xt");
    s.on(jingles).line(HandDrum, 0.34, 0, &again(shake, 4));

    let stair = |s: &mut Piece, lively: f32| {
        s.on(bed).line(HurdyGurdy, 0.34, 0, &under(&[home, fifth, sixth, third, dark, home, fifth, fifth]));
        s.on(lute).arp(Lute, 0.42, "D3", 1.0, "0 2 3 4 3 2");
        s.on(bass).arp(Pizzicato, 0.46, "A1", 1.0, "0 . 2 0 . .");
        s.on(wheel).line(HurdyGurdy, 0.78, 0, "G3:1 r:2 G3:.5 r:2.5 | D3:1 r:2 D3:.5 r:.5 D3:.5 r:1.5 | G3:1 r:2 G3:.5 r:2.5 | D3:1 r:2 D3:.5 r:.5 D3:.5 r:1.5
            | G3:1 r:2 G3:.5 r:2.5 | G3:1 r:2 G3:.5 r:.5 G3:.5 r:1.5 | D3:1 r:2 D3:.5 r:2.5 | D3:1 r:2 D3:.5 r:.5 D3:.5 r:1.5");
        s.on(skins).line(FieldDrum, 0.50, 0, &again(drum, 4)).drum(FrameDrum, 0.40, 1.0, "x..x.o | x.x.xo");
        s.on(jingles).line(HandDrum, 0.40, 0, &again(shake, 4));
        s.on(run).hairpin(lively, lively).arp(Spiccato, 0.42, "G3", 1.0, trot);
    };
    let tenor = "D4:6 | D4:3 F4:3 | E4:6 | F4:3 D4:3 | Eb4:6 | D4:3 G4:3 | F#4:6 | A3:6";

    s.section("stag", STAIR);
    stair(&mut s, 0.9);
    s.on(pipe).line(Recorder, 0.66, 0, &high.sing(STAG));
    s.on(horn).line(Horn, 0.66, 0, &low.sing(STAG));
    s.on(rook).line(Pizzicato, 0.50, 7, "r:4 D5:.25 E5 F#5 G5 A5:1").line(Rim, 0.40, 7, "r:5 C4:1");

    // Both feet on the ground first: the stair is for later.
    s.section("boar", "Gm | Dm | C | Gm/Bb | Cm9 | Ebmaj7 | D7 | D");
    s.on(bed).line(HurdyGurdy, 0.34, 0, &under(&[home, fifth, sixth, home, dark, dark, fifth, fifth]));
    s.on(bass).arp(Pizzicato, 0.50, "Bb1", 1.0, "0 . . 2 . 0");
    s.on(wheel).line(HurdyGurdy, 0.80, 0, &(again("G3:1.5 G3:.5 r:1 G3:1 r:2 | D3:1.5 D3:.5 r:1 D3:1 r:2", 3) + " | " + &again("D3:1.5 D3:.5 r:1 D3:1 r:2", 2)));
    s.on(skins).line(FieldDrum, 0.52, 0, &again("C4:2 C4:1 C#4:1 r:1 C#4:1 | C4:2 C4:1 C#4:1 E4:.5 E4 C#4:1", 4)).drum(Taiko, 0.34, 1.0, "x.ox..");
    s.on(jingles).line(HandDrum, 0.40, 0, &again("E4:3 E4:3 | E4:3 E4:1 E4:1 E4:1", 4));
    s.on(boar).line(Lute, 0.78, 0, &low.sing(BOAR));
    s.on(reed).line(Chalumeau, 0.66, 0, &low.sing(BOAR));
    s.on(bells).line(TubularBell, 0.42, 0, "D5:6 | r:6 | r:6 | r:6 | G4:6 | r:6 | r:6 | r:6");

    s.section("steps", STAIR);
    stair(&mut s, 1.1);
    s.on(pipe).line(
        Recorder,
        0.68,
        0,
        &high.sing(
            "1:.5 2:.5 3:1 5:1 5:1 6:.5 5:.5 4:1 | 2:.5 3:.5 5:1 7:1 7:1 8:.5 7:.5 6:1 | 8:1.5 7:.5 6:1 4:1 4:.5 5:.5 6:1 | 7:1 6:1 5:1 4:1 3:2
            | 4:.5 5:.5 6b:1 8:1 8:1 9:.5 8:.5 7:1 | 5:1 8:1 9:1 10:3 | 9:1 10:.5 9:.5 8:1 7#:1 6:1 7#:1 | 5:4 r:2",
        ),
    );
    s.on(inner).line(Horn, 0.44, 0, tenor);
    s.on(rook).line(Pizzicato, 0.50, 7, "r:4 D5:.25 E5 F#5 G5 A5:1").line(Rim, 0.40, 7, "r:5 C4:1");

    s.section("turn", TURN_CHORDS);
    s.on(strings).hairpin(0.8, 1.1).line(Strings, 0.74, 0, TURN);
    s.on(horn).octave(-1).line(Horn, 0.52, 0, TURN);
    s.on(bed).line(HurdyGurdy, 0.34, 0, &under(&[third, "C3+F3:6", home, dark, third, sixth, dark, fifth, fifth, "C#3+E3:6", "D3+F#3:6", home, dark, dark, dark, fifth]));
    s.on(inner).hairpin(0.8, 1.1).line(
        Horn,
        0.46,
        0,
        "F4:6 | A3:6 | Bb3:6 | G3:3 Bb3:3 | D4:6 | C4:3 E4:3 | G4:3 Eb4:3 | F#4:6 | F#4:6 | C#4:6 | D4:6 | B3:3 D4:3 | Eb4:6 | G4:3 Eb4:3 | Eb4:3 C4:3 | A3:6",
    );
    s.on(lute).arp(Pizzicato, 0.42, "D3", 1.0, "0 2 3 2 4 3");
    s.on(bass).arp(Pizzicato, 0.52, "D2", 1.0, "0 . 0 . 2 .");
    s.on(skins).line(FieldDrum, 0.46, 0, &again("C4:2 E4:2 E4:2 | C4:2 E4:2 C#4:1 C#4:1", 8)).drum(FrameDrum, 0.38, 1.0, "x.x.x.");
    s.on(jingles).line(HandDrum, 0.38, 0, &again("E4:2 E4:2 E4:2 | E4:2 E4:2 E4:1 E4:1", 8));
    s.on(run).drum(MidDrum, 0.46, 1.0, "x.x.xo").drum(Taiko, 0.44, 1.0, "X..... | X...x.");
    s.on(bells).line(TubularBell, 0.42, 8, "D5:6 | r:6 | r:6 | r:6");

    s.section("hall", "Gm | % | Ebmaj7 | D | Gm | % | Ebmaj7 | D");
    s.on(bed).line(HurdyGurdy, 0.34, 0, "G2+D3:6 | r:6 | G2+G3:6 | D3+A3:6 | G2+D3:6 | r:6 | G2+G3:6 | r:6");
    s.on(bells).line(Celesta, 0.44, 0, "G5:2 A5:1 Bb5:3 | r:6 | D6:2 Bb5:1 G5:3 | A5:6 | r:6 | r:3 D6:3 | r:6 | r:6");
    s.on(rook).line(Pizzicato, 0.50, 1, slide).line(Pizzicato, 0.46, 5, "r:4 D6:.25 C6 Bb5 A5 G5:1").line(Rim, 0.40, 1, "r:5 C4:1").line(Rim, 0.40, 5, "r:5 C4:1");
    s.on(lute).hairpin(0.7, 1.0).arp(Lute, 0.44, "G2", 1.0, "0 2 3 4 3 2");
    s.on(wheel).line(HurdyGurdy, 0.78, 4, "G3:1 r:2 G3:.5 r:2.5 | G3:1 r:2 G3:.5 r:.5 G3:.5 r:1.5 | G3:1 r:2 G3:.5 r:2.5 | D3:1 r:2 D3:.5 r:.5 D3:.5 r:1.5");
    s.on(skins).line(FieldDrum, 0.40, 0, &again("E4:3 E4:3 | E4:2 E4:2 E4:1 E4:1", 4));
    s.on(run).drum(FrameDrum, 0.44, 1.0, "x.ox.o | x.x.xt");
    s.on(jingles).line(HandDrum, 0.34, 0, &again(shake, 4));

    s.section("houses", STAIR);
    stair(&mut s, 1.1);
    s.on(both).line(Recorder, 0.66, 0, &high.sing(STAG));
    s.on(boar).line(Lute, 0.78, 0, &low.sing(BOAR));
    s.on(reed).line(Chalumeau, 0.66, 0, &low.sing(BOAR));
    s.on(inner).line(Horn, 0.44, 0, tenor);
    s.on(bells).line(TubularBell, 0.42, 0, "D5:6 | r:6 | r:6 | r:6 | G4:6 | r:6 | r:6 | r:6");

    parts::edge(&mut s, "D5 | %", 2, 0.5).line(Tremolo, 0.48, 0, "D6+A6:6 | D6+G6:6");
    parts::heart(&mut s, 0.5, "X.x.........");
    // The guards drum on rims, in the gait of the fight.
    parts::hunted(&mut s, "Gm | %", 2, 0.3).line(
        Spiccato,
        0.56,
        0,
        "G2:1 G2:.5 G2 Bb2:1 G2:1 G2:.5 G2 F2:1 | G2:1 D3:1 Db3:1 C3:1 Bb2:1 F2:1",
    );
    parts::drone(&mut s, 2, 0.4).line(HurdyGurdy, 0.56, 0, "G2+D3:12").line(Taiko, 0.34, 0, "C4:3 C4:3 | C4:2 C4:2 C4:2");
    parts::chase(&mut s, 2, 0.3)
        .line(FieldDrum, 0.60, 0, &again("C4:.5 E4 E4 C4:.5 E4 E4 C4:.5 E4 E4 C#4:.5 E4 E4 | C4:1 E4:.5 E4 C4:1 E4:.5 E4 D#4:1 D4:1", 1))
        .drum(MidDrum, 0.46, 1.0, "x..x.. | x.x.x.")
        .line(Brass, 0.50, 0, "G3+D4:1 r:5 | r:4 F3+C4:1 G3+D4:1");

    parts::glow(&mut s, "D5 | % | % | %", 4)
        .line(Chime, 0.44, 0, "D6:1 G6:1 A6:1 D7:3 | r:2 A6:1 G6:3 | D6:1 A6:1 G6:1 D6:3 | r:3 D7:3")
        .octave(-1)
        .line(Lute, 0.34, 0, "r:6 | D5:1 A5:1 G5:1 r:3 | r:6 | D5:1 G5:1 A5:1 r:3");
    parts::voices(&mut s, 2).line(Choir, 0.36, 0, "D3+D4+D5:12 | D3+D4+D5:12");
    parts::ache(&mut s, "Gm | % | Ebmaj7/G | D", 4, 0.5)
        .line(Strings, 0.40, 0, "G2+D3:12 | G2+Eb3:6 | D2+A2:6")
        .line(Chalumeau, 0.60, 0, "G3:1 Bb3:1 D4:1 D4:2 C4:1 | Bb3:6 | r:3 C4:1 Eb4:2 | D4:2 C4:1 A3:3");
    s
}

fn temple() -> Piece {
    let (mid, low, sun) = (Scale::new("G4", "dorian"), Scale::new("G3", "dorian"), Scale::new("G4", "major"));
    let [home, fifth, sixth, third, dark] = ["D3+G3:6", "D3+A3:6", "E3+G3:6", "D3+F3:6", "Eb3+G3:6"];
    let under = |notes: &[&str]| notes.join(" | ");
    let mut s = Piece::new(Music::Temple, 60.0, 3, "Gm");
    let bed = s.layer(parts::calm(Layer::new("bed", -8.0).rest().rate(Low).cell(2).wide(0.7).hall(0.6)).fade(Peril, 1.5, 0.2));
    let bell = s.layer(parts::calm(Layer::new("bell", -9.0).rest().rate(Low).cell(4).pan(0.4).hall(0.8)));
    let lute = s.layer(parts::calm(Layer::new("lute", -1.0).rate(Low).cell(4).pan(0.1).hall(0.5)).fade(Peril, 0.8, 0.4).pass(0, 2).melody());
    let horn = s.layer(parts::calm(Layer::new("horn", -1.0).rate(Low).cell(4).pan(-0.15).hall(0.6)).fade(Peril, 0.8, 0.4).pass(1, 2).melody());
    let hymn = s.layer(parts::calm(Layer::new("hymn", -2.0).rate(Low).cell(4).wide(0.5).hall(0.6)).fade(Peril, 0.8, 0.4).melody());
    let chords = s.layer(parts::calm(Layer::new("chords", -9.0).rate(Low).cell(2).pan(-0.3).hall(0.45)).fade(Motion, 0.10, 0.45).fade(Peril, 0.8, 0.4));
    let reed = s.layer(parts::calm(Layer::new("reed", -7.0).rate(Low).cell(4).pan(0.25).hall(0.55)).fade(Motion, 0.20, 0.60));
    let drops = s.layer(parts::calm(Layer::new("drops", -10.0).cell(4).pan(0.45).hall(0.7)).fade(Motion, 0.05, 0.35));
    let steps = s.layer(parts::calm(Layer::new("steps", -7.0).rate(Low).hall(0.4)).fade(Motion, 0.30, 0.65));
    let skins = s.layer(parts::calm(Layer::new("skins", -9.0).cell(2).hall(0.5)).fade(Motion, 0.45, 0.80).fade(Peril, 0.7, 0.3));

    let dripping = "D6:2 A5:1 | r:3 | r:1 G5:2 | r:3";
    s.section("crypt", "Gm | % | Ebmaj7/G | %");
    s.on(bed).line(Strings, 0.34, 0, &under(&[home, dark]));
    s.on(bell).line(TubularBell, 0.44, 0, "D4:3 | r:3 | r:3 | r:3");
    s.on(drops).line(Flageolet, 0.44, 0, dripping);
    s.on(steps).arp(Pizzicato, 0.40, "D2", 1.0, "0 . . . 2 .");
    s.on(skins).drum(BigFrame, 0.36, 1.0, "x.. | ..o");

    // The dance at half its pace, with a chord rolled under every other bar.
    let air = "1:1 3:1 5:1 | 5:2 4:1 | 2:1 5:1 7:1 | 7:2 6:1 | 8:2 6:1 | 4:2 5:1 | 7:1.5 6:.5 5:1 | 3:3
        | 4:1 5:1 6b:1 | 8:2 7:1 | 5:1.5 6b:.5 8:1 | 10:3 | 9:1.5 10:.5 8:1 | 7#:2 6:1 | 5:3 | r:3";
    s.section("air", "Gm9 | % | Dm9 | % | C6 | % | Bbmaj7 | % | Cm9 | % | Ebmaj7 | % | Am7b5 | D9 | Gm | %");
    s.on(bed).line(Strings, 0.34, 0, &under(&[home, fifth, sixth, third, dark, dark, "Eb3+G3:3 | D3+F#3:3", home]));
    s.on(lute).line(Lute, 0.70, 0, &mid.sing(air));
    s.on(lute).line(Lute, 0.42, 0, "G2:.125 D3:2.875 | r:3 | D3:.125 A3:2.875 | r:3 | C3:.125 G3:2.875 | r:3 | Bb2:.125 F3:2.875 | r:3 | C3:.125 G3:2.875 | r:3 | Eb3:.125 Bb3:2.875 | r:3 | A2:.125 Eb3:2.875 | D3:.125 A3:2.875 | G2:.125 D3:.125 G3:.125 Bb3:2.625 | r:3");
    s.on(horn).line(Horn, 0.60, 0, &low.sing(air));
    s.on(chords).arp(Pizzicato, 0.40, "D3", 0.5, "0 2 3 4 3 2 | . 2 3 4 3 2");
    s.on(reed).line(Chalumeau, 0.50, 8, "C4:3 | Eb4:2 D4:1 | G3:3 | Bb3:2 G3:1 | C4:3 | A3:2 C4:1 | Bb3:3 | r:1 A3:1 G3:1");
    s.on(bell).line(TubularBell, 0.42, 0, "r:3 | r:3 | D5:3 | r:3 | r:3 | r:3 | r:3 | r:3 | C5:3 | r:3 | r:3 | r:3 | r:3 | r:3 | G4:3 | r:3");
    s.on(steps).arp(Pizzicato, 0.42, "D2", 1.0, "0 . 2 | 3 . 2");
    s.on(skins).drum(BigFrame, 0.40, 1.0, "x..|o.t").drum(FrameDrum, 0.26, 1.0, "..o|..t");

    s.section("moat", "Ebmaj7 | % | Cm9 | % | Ebmaj7 | % | D7sus4 | D");
    s.on(bed).line(Strings, 0.34, 0, &under(&[dark, "r:6", dark, "r:6"]));
    s.on(drops).line(Flageolet, 0.44, 0, &format!("{dripping} | {dripping}")).line(Celesta, 0.30, 0, "r:2 G5:1 | Bb5:3 | r:3 | r:2 Eb5:1 | D5:3 | r:3 | r:1 G5:2 | F#5:3");
    s.on(reed).line(Chalumeau, 0.56, 0, "r:3 | r:1 G3:1 Bb3:1 | D4:2 C4:1 | G3:3 | r:3 | r:1 G3:1 Bb3:1 | D4:2 C4:1 | A3:3");
    s.on(bell).line(TubularBell, 0.42, 0, "r:3 | r:3 | G4:3 | r:3 | r:3 | r:3 | D4:3 | r:3");
    s.on(steps).arp(Pizzicato, 0.42, "D2", 1.0, "0 . . | . 2 .");
    s.on(skins).drum(BigFrame, 0.38, 1.0, "x..|..o");

    let boar = "8:3 | 5:2 3:1 | 7:3 | 5:2 2:1 | 6:2 5:1 | 6:1 7:1 8:1 | 5:2 3:1 | 3:1 5:2 | 4:3 | 6:2 4:1 | 8:3 | 5:2 3:1 | 5:2 4:1 | 2:3 | 2:1 3:1 2:1 | 1:3";
    s.section("rose", "G | % | D/F# | % | C/E | % | G/D | % | C | % | Em7 | % | G/D | D | D7 | G");
    s.on(hymn).hairpin(0.85, 1.05).line(Organ, 0.56, 0, &sun.sing(boar)).line(
        Organ,
        0.44,
        0,
        "B3+D4:6 | A3+D4:6 | G3+C4:6 | B3+D4:6 | G3+C4:6 | B3+E4:6 | B3+D4:3 | F#3+C4:3 | F#3+C4:3 | G3+B3:3",
    );
    s.on(bed).line(Strings, 0.34, 0, &under(&[home, fifth, sixth, home, sixth, sixth, "D3+G3:3 | D3+F#3:3", "D3+F#3:3 | D3+G3:3"]));
    s.on(chords).arp(Pizzicato, 0.42, "D3", 0.5, "0 2 3 4 5 4 | . 3 4 5 4 3");
    s.on(reed).line(Choir, 0.44, 8, "E4:3 | C5:2 G4:1 | B4:3 | G4:2 B4:1 | B4:3 | A4:3 | F#4:2 A4:1 | G4:3");
    s.on(bell).line(TubularBell, 0.46, 0, "G4:3 | r:3 | r:3 | r:3 | r:3 | r:3 | D5:3 | r:3 | G4:3 | r:3 | r:3 | r:3 | r:3 | r:3 | r:3 | G4:3");
    s.on(steps).arp(Pizzicato, 0.44, "D2", 1.0, "0 . 2 | 3 . 2");
    s.on(skins).drum(BigFrame, 0.42, 1.0, "x..|o.t").drum(FrameDrum, 0.26, 1.0, "..o|..t");

    parts::edge(&mut s, "D5 | % | % | %", 4, 0.6).line(Tremolo, 0.46, 0, "D6+A6:6 | D6+G6:6");
    parts::heart(&mut s, 0.25, "X.x.........");
    parts::hunted(&mut s, "Gm | %", 2, 0.4).line(
        Spiccato,
        0.54,
        0,
        "G2:.5 G2:.25 G2 Bb2:.5 G2:.5 G2:.25 G2 F2:.5 | G2:.5 D3 Db3 C3 Bb2 F2",
    );
    parts::drone(&mut s, 2, 0.5).line(HurdyGurdy, 0.56, 0, "G2+D3:6").line(Taiko, 0.34, 0, "C4:1.5 C4:1.5 | C4:1 C4:1 C4:1");
    parts::chase(&mut s, 2, 0.4)
        .line(FieldDrum, 0.58, 0, "C4:.25 E4 E4 C4 E4 E4 C4 E4 E4 C#4 E4 E4 | C4:.5 E4:.25 E4 C4:.5 E4:.25 E4 D#4:.5 D4:.5")
        .drum(MidDrum, 0.46, 0.5, "x..x.. | x.x.x.")
        .line(Brass, 0.50, 0, "G3+D4:.5 r:2.5 | r:1.5 F3+C4:.5 G3+D4:.5 r:.5");
    parts::glow(&mut s, "D5 | % | % | %", 4)
        .line(Chime, 0.44, 0, "D6:.5 G6:.5 A6:.5 D7:1.5 | r:1 A6:.5 G6:1.5 | D6:.5 A6:.5 G6:.5 D6:1.5 | r:1.5 D7:1.5")
        .octave(-1)
        .line(Lute, 0.34, 0, "r:3 | D5:.5 A5:.5 G5:.5 r:1.5 | r:3 | D5:.5 G5:.5 A5:.5 r:1.5");
    parts::voices(&mut s, 2).line(Choir, 0.36, 0, "D3+D4+D5:6 | D3+D4+D5:6");
    parts::ache(&mut s, "Gm | % | Cm6/G | D", 4, 0.6).line(Chalumeau, 0.58, 0, "G3:1 Bb3:1 D4:1 | D4:2 C4:1 | r:1 C4:1 Eb4:1 | D4:1 C4:1 A3:1");
    s
}

fn combat() -> Piece {
    let (high, low) = (Scale::new("G4", "dorian"), Scale::new("G3", "dorian"));
    let stair = "Gm | Dm/F | C/E | Bb/D | Cm9 | Gm/Bb | D/A | D";
    let gallop = "0! . 0 0 2 . 3! . 0 0 2 . | 0! . 0 0 3! . 0 0 2! . 0 0";
    // Two threes, then three pairs.
    let (big, side) = ("X..X.. | X.X.X.", "C4:1 E4:.5 E4 C#4:1 C4:1 E4:.5 E4 C#4:1 | D4:1 E4:.5 E4 D4:1 E4:.5 E4 D4:1 D#4:1");
    let mut s = Piece::new(Music::Combat, 252.0, 6, "Gm");
    s.loops = vec![(4, 52)];
    let ostinato = s.layer(Layer::new("ostinato", -4.0).rate(Low).cell(2).pan(-0.2).hall(0.25));
    let bass = s.layer(Layer::new("bass", -6.0).rate(Low).hall(0.1));
    let drum = s.layer(Layer::new("drum", -3.5).cell(2).pan(0.1).hall(0.25).fade(Danger, -0.4, 0.30));
    let big_drum = s.layer(Layer::new("taiko", -4.0).cell(2).hall(0.2).fade(Danger, 0.0, 0.40));
    let mids = s.layer(Layer::new("mids", -6.0).cell(2).pan(-0.1).hall(0.22).fade(Danger, 0.20, 0.50).fade(Wounded, 1.3, 0.6));
    let air = s.layer(Layer::new("air", -10.0).rate(High).pan(0.25).hall(0.25).fade(Danger, 0.05, 0.40));
    let strings = s.layer(Layer::new("strings", -0.5).rate(Low).cell(4).pan(-0.25).wide(0.5).hall(0.35).fade(Danger, -0.2, 0.35).fade(Wounded, 1.2, 0.5).melody());
    let brass = s.layer(Layer::new("brass", 0.0).cell(4).pan(0.25).hall(0.35).fade(Danger, -0.1, 0.40).fade(Wounded, 1.1, 0.5).melody());
    let wheel = s.layer(Layer::new("wheel", -9.0).rate(Low).cell(2).pan(-0.35).hall(0.2).fade(Danger, -0.4, 0.3));
    let chords = s.layer(Layer::new("chords", -9.0).rate(Low).cell(2).wide(0.8).hall(0.4).fade(Danger, 0.35, 0.65));
    let stabs = s.layer(Layer::new("stabs", -5.0).cell(2).hall(0.3).fade(Danger, 0.60, 0.90));
    let bells = s.layer(Layer::new("bells", -7.0).cell(4).pan(0.4).hall(0.5).fade(Danger, 0.70, 0.95));

    let grind = "G3:2 G3:1 G3:2 G3:1 | D3:2 D3:2 D3:2 | G3:2 G3:1 G3:2 G3:1 | D3:2 D3:2 D3:2 | G3:2 G3:1 G3:2 G3:1 | G3:2 G3:2 G3:2 | D3:2 D3:1 D3:2 D3:1 | D3:2 D3:2 D3:2";
    // Everything that drives; `pairs` is half the number of bars.
    let beat = |s: &mut Piece, pairs: usize| {
        s.on(ostinato).arp(Spiccato, 0.64, "D3", 0.5, gallop);
        s.on(bass).arp(Bass, 0.70, "E1", 1.0, "0! . 0 0 . 0 | 0! . 0 . 0 .");
        s.on(drum).line(FieldDrum, 0.84, 0, &again(side, pairs));
        s.on(big_drum).drum(Taiko, 0.88, 1.0, big);
        s.on(mids).drum(MidDrum, 0.56, 1.0, "..x..x | .x.x.x").drum(HighDrum, 0.34, 0.5, "..o..o..o.oo | o..oo..oo.oo");
        s.on(air).line(HandDrum, 0.46, 0, &again("E4:1 r:1 E4:1 E4:1 r:1 E4:1 | E4:2 E4:2 E4:1 E4:1", pairs));
    };

    s.section("tucket", "Gm | % | Eb/G | D");
    beat(&mut s, 2);
    s.on(air).hit(Cymbal, 0.60, 0.0);
    s.on(wheel).line(HurdyGurdy, 0.80, 0, "G3:2 G3:1 G3:2 G3:1 | G3:2 G3:2 G3:2 | G3:2 G3:1 G3:2 G3:1 | D3:2 D3:2 D3:2");
    s.on(brass).line(Brass, 0.80, 0, "G3+D4:2 G3+D4:1 G3+D4:3 | r:2 D4:1 G4:1 A4:1 Bb4:1 | G4:2 Eb4:1 Bb3:3 | A3:2 D4:2 F#4:2");

    s.section("stag", stair);
    beat(&mut s, 4);
    s.on(wheel).line(HurdyGurdy, 0.80, 0, grind);
    s.on(strings).line(Strings, 0.84, 0, &high.sing(STAG)).octave(-1).line(Strings, 0.60, 0, &high.sing(STAG));
    s.on(brass).line(Horn, 0.60, 0, "r:6 | r:3 D4:2 A3:1 | r:6 | D4:2 Bb3:2 D4:2 | r:6 | r:3 D4:2 Bb3:1 | r:6 | A3:1 Bb3:1 A3:1 D4:3");

    s.section("blades", "Gm | Ab/G | Gm | Ab/G | Cm | Db/C | D5 | D7");
    beat(&mut s, 4);
    s.on(strings).line(Strings, 0.78, 0, "G5:1 r:1 G5:1 F5:1 G5:1 r:1 | Ab5:2 G5:2 Eb5:2 | G5:1 r:1 G5:1 Bb5:1 G5:1 r:1 | C6:2 Ab5:2 Eb5:2
        | C6:1 r:1 C6:1 Bb5:1 C6:1 r:1 | Db6:2 Ab5:2 F5:2 | D5:1 A5:1 D6:1 D5:1 A5:1 D6:1 | F#6:2 C6:2 A5:2");
    s.on(stabs).line(Brass, 0.72, 0, "G2+D3+Bb3:1 r:2 G2+D3+Bb3:1 r:2 | Ab2+Eb3+C4:1 r:1 Ab2+Eb3+C4:1 r:1 Ab2+Eb3+C4:1 r:1 | G2+D3+Bb3:1 r:2 G2+D3+Bb3:1 r:2 | Ab2+Eb3+C4:1 r:1 Ab2+Eb3+C4:1 r:1 Ab2+Eb3+C4:1 r:1
        | C3+G3+Eb4:1 r:2 C3+G3+Eb4:1 r:2 | Db3+Ab3+F4:1 r:1 Db3+Ab3+F4:1 r:1 Db3+Ab3+F4:1 r:1 | D3+A3+D4:1 r:2 D3+A3+D4:1 r:2 | D3+A3+C4:1 r:1 D3+A3+C4:1 r:1 D3+A3+C4:1 r:1");

    s.section("boar", stair);
    beat(&mut s, 4);
    s.on(wheel).line(HurdyGurdy, 0.80, 0, grind);
    s.on(air).hit(Cymbal, 0.50, 0.0);
    s.on(brass).line(Brass, 0.84, 0, &low.sing(BOAR)).octave(-1).line(LowBrass, 0.70, 0, &low.sing(BOAR));

    s.section("turn", TURN_CHORDS);
    beat(&mut s, 8);
    s.on(air).hit(Cymbal, 0.50, 0.0).hit(Cymbal, 0.50, 48.0).swell_out(0.60);
    s.on(chords).pad(Strings, 0.38, 2, "F3");
    s.on(strings).hairpin(0.85, 1.05).line(Strings, 0.84, 0, TURN).octave(-1).line(Strings, 0.56, 0, TURN);
    s.on(brass).line(
        Horn,
        0.76,
        0,
        "F4:6 | A3:4 C4:2 | Bb3:6 | G3:4 Bb3:2 | D4:6 | C4:4 E4:2 | G4:4 Eb4:2 | F#4:6 | F#4:6 | C#4:4 E4:2 | D4:6 | B3:4 D4:2 | Eb4:6 | G4:4 Eb4:2 | Eb4:4 C4:2 | A3:2 D4:2 F#4:2",
    );

    s.section("houses", stair);
    beat(&mut s, 4);
    s.on(wheel).line(HurdyGurdy, 0.80, 0, grind);
    s.on(air).hit(Cymbal, 0.62, 0.0).swell_out(0.5);
    s.on(strings).line(Strings, 0.84, 0, &high.sing(STAG)).octave(-1).line(Strings, 0.60, 0, &high.sing(STAG));
    s.on(brass).line(Brass, 0.80, 0, &low.sing(BOAR)).octave(-1).line(LowBrass, 0.70, 0, &low.sing(BOAR));
    s.on(bells).line(TubularBell, 0.70, 0, "D5:6 | r:6 | r:6 | r:6 | G4:6 | r:6 | r:6 | r:6");

    parts::fight::edge(&mut s, "D5 | %", 2, 0.5).line(Tremolo, 0.50, 0, "D6+A6:12");
    parts::fight::heart(&mut s, 1.0, "X.x.........");
    parts::fight::ache(&mut s, "Gm | % | % | %", 4, 0.6).line(Choir, 0.50, 0, "G2+D3:24").line(Strings, 0.44, 0, "G1:24");
    s
}
