//! Tombs in the eastern desert: the slow shadow of noon, and respect for those who sleep below.
//!
//! One tune for everything: a call that leaps a fifth and comes down step by step, long, long, short, as somebody walks through deep sand.
//! Where it is silent, low voices walk the Dawn motif over whole bars.
//!
//! - Explore (D phrygian dominant, 4/4 with a limp of 3+3+2): oud and reed flute take turns; the river brings a cool B flat major.
//! - Temple (the same scale, 3/4 that leans on the second beat): the call as a slow procession, in bars as long as those outside.
//! - Combat (twice as fast as Explore): the call shouted, over frame drums and a riff that stings on E flat.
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
    Suite::new([explore(), temple(), combat()])
}

fn desert(tonic: &str) -> Scale {
    Scale::new(tonic, "phrygian dominant")
}
/// A line of two bars, as often as it takes.
fn again(line: &str, times: usize) -> String {
    vec![line; times].join(" | ")
}

/// The ground under the call. It hardly moves, like the heat.
const GROUND: &str = "D5 | D | Gm/D | D | D5 | Am7b5 | Gm | D | Gm | D/F# | Ebmaj7 | D | D5 | D | Cm | D5";

fn explore() -> Piece {
    let (low, high) = (desert("D4"), desert("D5"));
    let mut s = Piece::new(Music::Explore, 66.0, 4, "Dm");
    s.entries = vec![0, 8];
    let bed = s.layer(parts::calm(Layer::new("bed", -7.0).rest().rate(Low).cell(2).wide(0.8).hall(0.5)).fade(Peril, 1.5, 0.2));
    let haze = s.layer(parts::calm(Layer::new("haze", -12.0).rest().rate(Low).cell(4).pan(0.3).hall(0.7)).fade(Peril, 0.7, 0.3));
    let oud = s.layer(parts::calm(Layer::new("oud", 0.0).cell(4).pan(-0.15).hall(0.35)).fade(Peril, 0.7, 0.3).melody());
    let call = s.layer(parts::calm(Layer::new("call", 0.0).cell(4).pan(-0.15).hall(0.35)).fade(Peril, 0.7, 0.3).pass(0, 2).melody());
    let answer = s.layer(parts::calm(Layer::new("answer", -5.0).rate(Low).cell(4).pan(0.3).hall(0.65)).fade(Motion, 0.05, 0.35).fade(Peril, 0.7, 0.3).pass(0, 2));
    let reed = s.layer(parts::calm(Layer::new("reed", 0.0).rate(Low).cell(4).pan(0.12).hall(0.55)).fade(Peril, 0.7, 0.3).pass(1, 2).melody());
    let river = s.layer(parts::calm(Layer::new("river", 0.0).cell(4).pan(-0.1).wide(0.5).hall(0.5)).fade(Motion, 0.05, 0.30).fade(Peril, 0.7, 0.3).melody());
    let voices = s.layer(parts::calm(Layer::new("low voices", -7.0).rate(Low).cell(2).wide(0.5).hall(0.6)).fade(Motion, 0.10, 0.45).fade(Peril, 0.7, 0.3));
    let strum = s.layer(parts::calm(Layer::new("strum", -9.0).rate(Low).pan(-0.35).hall(0.3)).fade(Motion, 0.15, 0.45).fade(Peril, 0.7, 0.3));
    let bass = s.layer(parts::calm(Layer::new("bass", -7.0).rate(Low).hall(0.15)).fade(Motion, 0.20, 0.50).fade(Peril, 0.8, 0.4));
    let skins = s.layer(parts::calm(Layer::new("skins", -7.0).cell(2).pan(0.1).hall(0.3)).fade(Motion, 0.30, 0.60).fade(Peril, 0.6, 0.2));
    let jingles = s.layer(parts::calm(Layer::new("jingles", -14.0).rate(High).pan(0.4).hall(0.25)).fade(Motion, 0.55, 0.90).fade(Peril, 0.6, 0.2));
    let stride = s.layer(parts::calm(Layer::new("stride", -8.0).rate(Low).pan(-0.1).hall(0.3)).fade(Motion, 0.65, 0.95).fade(Peril, 0.6, 0.2));

    let (limp, lilt) = ("C4:1.5 C#4:1.5 C#4:1 | C4:1 D4:.5 C#4:1 D4:.5 C#4:.5 D4:.5", "C4:1.5 C#4:1 D4:.5 C#4:1 | C4:1 D4:.25 D4:.25 C4:1 D4:.5 C#4:.5 D4:.25 D4:.25");
    let bells = "E4:.5 F4:.25 F4:.25 F4:.5 E4:.5 F4:.25 F4:.25 F4:.5 E4:.5 F4:.5";
    let canter = ("0! . 0 1 . 0 2 .", "x..x..o.");

    // Nobody about. The oud tunes itself to the place, with long silences.
    s.section("heat", "D5 | % | % | % | % | % | % | %");
    s.on(bed).pad(Pad, 0.44, 2, "D3").line(Strings, 0.30, 0, &again("D2:8 |", 4));
    s.on(haze).line(BowedMetal, 0.40, 0, "D5:8 | | A4:8 | | D5:8 | | A4:8 |");
    s.on(oud).line(
        Oud,
        0.50,
        0,
        &low.sing("r:1 1:.5 2:.5 3:2 | r:4 | r:1 5:.5 4:.5 3:.5 2:.5 1:1 | r:4 | r:2 1:.5 3:.5 4:.5 3:.5 | 5:3 r:1 | r:1 6:.5 5:.5 4:.5 3:.5 2:1 | 1:3 r:1"),
    );
    s.on(bass).line(Upright, 0.44, 0, &again("D2:3 A2:1 | D2:3 r:1", 4));
    s.on(skins).line(HandDrum, 0.40, 0, &again("C4:3 D4:1 | r:1.5 D4:1.5 D4:1", 4));
    s.on(stride).drum(BigFrame, 0.50, 0.5, "x.....t.|x...t...");

    // The call, by the oud with an answer from far away, or by the flute itself.
    s.section("noon", GROUND);
    s.on(bed).pad(Pad, 0.42, 3, "D3").arp(Strings, 0.30, "D2", 4.0, "0");
    s.on(call).line(
        Oud,
        0.66,
        0,
        &low.sing(
            "1:1.5 5:1.5 4:1 | 3:1.5 4:.5 3:1 2:1 | 1:3 r:1 | r:4 | 1:1.5 5:1.5 6:1 | 7:1.5 6:.5 5:2 | 4:1 5:.5 4:.5 3:1 2:1 | 3:3 r:1
            | 8:1.5 7:.5 6:1 7:1 | 5:3 r:1 | 6:1.5 5:.5 4:1 5:1 | 3:3 r:1 | 1:1.5 5:1.5 4:1 | 3:1.5 4:.5 3:1 2:1 | 2:1.5 1:.5 0:1 2:1 | 1:3 r:1",
        ),
    );
    s.on(answer).line(
        Ney,
        0.50,
        0,
        &high.sing(
            "r:4 | r:4 | r:2 4:2 | 4:.5 5:.5 4:.5 2:.5 3:2 | r:4 | r:4 | r:4 | r:2 5:.5 6:.5 5:1
            | r:4 | r:1 5:.5 6:.5 5:2 | r:4 | r:1 5:.5 4:.5 3:2 | r:4 | r:4 | r:4 | r:1 5:3",
        ),
    );
    s.on(reed).line(
        Ney,
        0.62,
        0,
        &high.sing(
            "1:1.5 5:1.5 4:1 | 3:1.5 4:.5 3:1 2:1 | 1:3 r:1 | r:2.5 0:.5 1:.5 2:.5 | 1:1.5 5:1.5 6:1 | 7:1 6:.5 7:.5 5:2 | 4:1 5:.5 4:.5 3:1 2:1 | 3:3 r:1
            | 8:1.5 7:.5 6:1 7:1 | 5:3 r:1 | 6:1 5:.5 6:.5 4:1 5:1 | 3:2 r:2 | 1:1.5 5:1.5 4:1 | 3:1 4:.5 5:.5 3:1 2:1 | 2:1.5 1:.5 0:1 2:1 | 1:3 r:1",
        ),
    );
    s.on(strum).arp(Oud, 0.44, "D3", 0.5, "0 . 2 3 . 2 4 .");
    s.on(bass).arp(Upright, 0.50, "D2", 0.5, "0! . . 0 . . 2 .");
    s.on(skins).line(HandDrum, 0.52, 0, &again(limp, 8));
    s.on(jingles).line(HandDrum, 0.40, 0, &again(bells, 16));
    s.on(stride).arp(Spiccato, 0.44, "D3", 0.5, canter.0).drum(BigFrame, 0.56, 0.5, canter.1);

    // The shadow moves over the court: voices on G A Bb D Bb A G, one bar each.
    s.section("shadow", "Gm | D/A | Gm/Bb | D | Gm/Bb | D/A | Gm | F");
    s.on(voices).hairpin(0.75, 1.05).line(Choir, 0.52, 0, "G3+D4:4 | A3+D4:4 | Bb3+G4:4 | D4+A4:4 | Bb3+G4:4 | A3+F#4:4 | G3+D4:4 | F3+C4:4");
    s.on(bed).pad(Pad, 0.40, 3, "D3").arp(Strings, 0.36, "D2", 4.0, "0");
    s.on(oud).line(
        Oud,
        0.50,
        0,
        "r:4 | r:2 D5:.25 D5 D5 D5 C5:.5 D5:.5 | r:4 | r:2 D5:.25 D5 Eb5 D5 C5:.5 A4:.5 | r:4 | r:2 D5:.25 D5 C5 Bb4 A4:.5 F#4:.5 | G4:3 r:1 | r:4",
    );
    s.on(strum).arp(Oud, 0.42, "D3", 0.5, "0 . . 2 . . 3 .");
    s.on(bass).arp(Upright, 0.50, "D2", 0.5, "0 . . . . . 0 .");
    s.on(skins).line(HandDrum, 0.46, 0, &again("C4:1.5 D4:1.5 C#4:1 | D4:1.5 C#4:2.5", 4));
    s.on(stride).arp(Spiccato, 0.40, "D3", 0.5, "0 . 0 0 . 0 0 .").drum(BigFrame, 0.50, 0.5, canter.1);

    // Green water after the sand: the same call in major, until the ground of the tombs takes it back.
    s.section("river", "Bb | Gm7 | Ebmaj7 | F | Bb | Dm7 | Ebmaj7 | F | Gm | Cm6 | Cm | D");
    s.on(river).hairpin(0.9, 1.05).line(
        Strings,
        0.70,
        0,
        "Bb4:1.5 F5:1.5 Eb5:1 | D5:1.5 Eb5:.5 D5:1 C5:1 | Bb4:3 r:1 | r:4 | Bb4:1.5 F5:1.5 G5:1 | A5:1.5 G5:.5 F5:2 | G5:1 F5:.5 Eb5:.5 D5:1 Eb5:1 | C5:3 r:1
        | G5:1.5 A5:.5 Bb5:2 | A5:1.5 G5:.5 Eb5:2 | G5:1 F#5:1 Eb5:1 C5:1 | D5:3 r:1",
    );
    s.on(oud).line(Oud, 0.48, 3, "r:1 F4:.5 G4:.5 A4:.5 C5:.5 D5:.5 C5:.5").line(Oud, 0.48, 7, "r:2 F4:.5 G4:.5 A4:.5 C5:.5");
    s.on(voices).line(
        Choir,
        0.42,
        0,
        "F3+D4:4 | F3+D4:4 | G3+D4:4 | A3+C4:4 | Bb3+D4:4 | A3+D4:4 | G3+Bb3:4 | A3+C4:4 | Bb3+D4:4 | G3+C4:4 | G3+C4:4 | A3+D4:4",
    );
    s.on(bed).pad(Pad, 0.40, 3, "D3").arp(Strings, 0.34, "D2", 4.0, "0");
    s.on(strum).arp(Oud, 0.44, "D3", 0.5, "0 . 2 3 . 4 3 .");
    s.on(bass).arp(Upright, 0.50, "D2", 0.5, "0! . . 0 . . 2 .");
    s.on(skins).line(HandDrum, 0.52, 0, &again(lilt, 6));
    s.on(jingles).line(HandDrum, 0.40, 0, &again(bells, 12));
    s.on(stride).arp(Spiccato, 0.44, "D3", 0.5, canter.0).drum(BigFrame, 0.56, 0.5, canter.1);

    s.section("dust", "D5 | % | % | %");
    s.on(bed).pad(Pad, 0.44, 2, "D3").line(Strings, 0.30, 0, &again("D2:8 |", 2));
    s.on(haze).line(BowedMetal, 0.40, 0, "D5:8 | | A4:8 |");
    s.on(oud).line(Oud, 0.46, 0, &low.sing("r:4 | r:1 5:1.5 4:.5 3:.5 2:.5 | 1:3 r:1 | r:4"));
    s.on(bass).line(Upright, 0.44, 0, &again("D2:3 A2:1 | D2:3 r:1", 2));
    s.on(skins).line(HandDrum, 0.40, 0, &again("C4:3 D4:1 | r:1.5 D4:1.5 D4:1", 2));

    // Loose sand runs over the lip.
    parts::edge(&mut s, "D5 | %", 2, 0.6).line(Glass, 0.56, 0, "A5+D6:4 | D6:2 Eb6:1 D6:1").line(SeedRattle, 0.50, 0, "D4:2 D4:2 | D4:2 D4:2");
    parts::heart(&mut s, 0.25, "X.x.....X.x.....");
    parts::hunted(&mut s, "D5 | %", 2, 0.25)
        .line(Oud, 0.62, 0, "D3:.75 D3:.75 Eb3:.5 D3:.75 F#3:.75 Eb3:.5 | D3:.75 D3:.75 Eb3:.5 D3:.5 C3:.5 D3:1")
        .line(JawHarp, 0.50, 0, "D2:1.5 D2:1.5 D2:1 | D2:1.5 D2:1 D2:.5 D2:1");
    parts::drone(&mut s, 2, 0.4).line(Strings, 0.50, 0, "D2+A2:8 |").drum(BigFrame, 0.60, 0.5, "x.....x.|x..o....");
    parts::chase(&mut s, 2, 0.3)
        .line(HandDrum, 0.66, 0, "C4:.5 D#4:.25 C#4 C4 D4 C4:.5 D#4:.25 C#4 C4 C4 D#4:.5 C4:.25 D4 | C4:.5 D#4:.25 C#4 C4 D4 C4:.5 D#4:.25 D#4 C4 D#4 C4 D#4 C4 C4")
        .drum(BigFrame, 0.70, 0.5, "X..X..X.")
        .line(MuteBrass, 0.60, 0, "A3:1.5 Bb3:1.5 A3:1 | A3:1.5 C4:.5 Bb3:.5 A3:1.5");

    parts::glow(&mut s, "D5 | % | % | %", 4)
        .line(Flageolet, 0.56, 0, "D5:.75 A5:.75 D6:.5 G6:2 | r:.75 A5:.75 G6:.5 D6:2 | G5:.75 D6:.75 A6:.5 G6:2 | r:.75 D6:.75 A6:2.5")
        .line(Chime, 0.34, 0, "r:2 D7:2 | r:4 | r:2 A6:2 | r:4");
    parts::voices(&mut s, 4).line(Choir, 0.36, 0, "D4+D5:8 | | D4+D5:8 |");
    parts::ache(&mut s, "Gm | Cm6/G | Gm | D", 4, 0.55)
        .arp(Strings, 0.40, "D2", 4.0, "0")
        .pad(Pad, 0.40, 3, "D3")
        .line(Duduk, 0.60, 0, "Bb4:1.5 A4:1.5 G4:1 | A4:1.5 G4:.5 Eb4:2 | D4:1 G4:1.5 A4:.5 G4:1 | F#4:1.5 Eb4:.5 D4:2");
    s
}

fn temple() -> Piece {
    let (low, high) = (desert("D4"), desert("D5"));
    let mut s = Piece::new(Music::Temple, 49.5, 3, "Dm");
    s.entries = vec![0, 8];
    let bed = s.layer(parts::calm(Layer::new("bed", -7.0).rest().rate(Low).cell(2).wide(0.7).hall(0.65)).fade(Peril, 1.5, 0.2));
    let drops = s.layer(parts::calm(Layer::new("drops", -8.0).rest().rate(Low).cell(4).pan(0.3).hall(0.8)));
    let duduk = s.layer(parts::calm(Layer::new("duduk", 0.0).rate(Low).cell(4).pan(0.1).hall(0.6)).fade(Peril, 0.8, 0.4).pass(0, 2).melody());
    let hands = s.layer(parts::calm(Layer::new("hands", 0.0).cell(4).pan(-0.15).hall(0.55)).fade(Peril, 0.8, 0.4).pass(1, 2).melody());
    let oud = s.layer(parts::calm(Layer::new("oud", 0.0).cell(4).pan(-0.15).hall(0.55)).fade(Peril, 0.8, 0.4).melody());
    let ney = s.layer(parts::calm(Layer::new("ney", -5.0).rate(Low).cell(4).pan(0.3).hall(0.7)).fade(Motion, 0.05, 0.35).fade(Peril, 0.8, 0.4));
    let choir = s.layer(parts::calm(Layer::new("choir", -3.0).rate(Low).cell(2).wide(0.6).hall(0.7)).fade(Motion, 0.05, 0.35).fade(Peril, 0.8, 0.4));
    let strum = s.layer(parts::calm(Layer::new("strum", -9.0).rate(Low).pan(-0.35).hall(0.45)).fade(Motion, 0.10, 0.45).fade(Peril, 0.8, 0.4));
    let bass = s.layer(parts::calm(Layer::new("bass", -7.0).rate(Low).hall(0.3)).fade(Motion, 0.25, 0.55));
    let skins = s.layer(parts::calm(Layer::new("skins", -7.0).pan(0.1).hall(0.5)).fade(Motion, 0.35, 0.70).fade(Peril, 0.7, 0.3));
    let tread = s.layer(parts::calm(Layer::new("tread", -8.0).rate(Low).cell(2).hall(0.5)).fade(Motion, 0.50, 0.85).fade(Peril, 0.7, 0.3));

    s.section("vault", "D5 | % | % | % | % | % | % | %");
    s.on(bed).line(Pad, 0.44, 0, &again("D3+A3:6 |", 4)).line(Strings, 0.32, 0, &again("D2:6 |", 4));
    s.on(drops).line(Flageolet, 0.54, 0, "r:1 D6:2 | r:3 | r:2 A5:1 | r:3 | r:1 A5:2 | r:3 | r:1.5 A5:1.5 | r:3");
    s.on(oud).line(Oud, 0.42, 2, &low.sing("r:1 1:.5 2:.5 3:1 | r:3 | r:3 | r:3 | r:1 3:.5 2:.5 1:1 | r:3"));
    s.on(tread).line(BigFrame, 0.50, 0, &again("C4:3 | r:3", 4));
    s.on(bass).line(Upright, 0.40, 0, &again("D2:3 | r:2 A2:1", 4));

    // The leap now lands on the second beat and stays there, as mourners pause between two steps.
    s.section("procession", GROUND);
    s.on(bed).pad(Pad, 0.42, 3, "D3").arp(Strings, 0.34, "D2", 3.0, "0");
    s.on(duduk).line(
        Duduk,
        0.58,
        0,
        &low.sing(
            "1:1 5:2 | 4:1 3:1.5 2:.5 | 1:2 r:1 | r:3 | 1:1 5:2 | 7:1 6:.5 5:1.5 | 4:1 5:.5 4:.5 2:1 | 3:2 r:1
            | 8:1 7:1 6:1 | 5:2 r:1 | 6:1 5:.5 4:.5 5:1 | 3:2 r:1 | 1:1 5:2 | 4:1 3:1.5 2:.5 | 2:1 1:.5 0:.5 2:1 | 1:2 r:1",
        ),
    );
    s.on(hands).line(
        Oud,
        0.54,
        0,
        &low.sing(
            "1:1 5:1 5:.25 5 5 5 | 4:1 3:1 4:.25 3 2:.5 | 1:2 r:1 | r:3 | 1:1 5:1 5:.25 5 6 5 | 7:1 6:.5 5:1.5 | 4:.5 5:.5 4:.5 3:.5 2:1 | 3:2 r:1
            | 8:1 7:.5 8:.5 6:1 | 5:2 r:1 | 6:.5 7:.5 6:.5 5:.5 4:1 | 3:2 r:1 | 1:1 5:1 5:.25 5 5 5 | 4:1 3:1 4:.25 3 2:.5 | 2:1 1:.5 0:.5 2:1 | 1:2 r:1",
        ),
    );
    s.on(drops).line(Flageolet, 0.48, 3, "r:1 A5:.5 G5:.5 D6:1").line(Flageolet, 0.48, 11, "r:1 D6:.5 A5:1.5").line(Flageolet, 0.48, 15, "r:1 D6:2");
    s.on(strum).arp(Oud, 0.42, "D3", 0.5, "0 . 2 . 3 .");
    s.on(bass).arp(Upright, 0.46, "D2", 1.0, "0 2 .");
    s.on(skins).line(HandDrum, 0.44, 0, &again("C4:1 C#4:1.5 D4:.5 | C4:1 C#4:1 D4:.5 D4:.5", 8));
    s.on(tread).drum(BigFrame, 0.52, 1.0, "xo.|x..");

    // The names of the dead: no tune, only voices whose basses climb D Eb F# A and come down again.
    s.section("names", "D | Cm/Eb | D/F# | D/A | D/F# | Cm/Eb | D | D5");
    s.on(choir).hairpin(0.85, 1.05).line(Choir, 0.60, 0, "D3+A3+D4:3 | Eb3+G3+C4:3 | F#3+A3+D4:3 | A3+D4+F#4:3 | F#3+A3+D4:3 | Eb3+G3+C4:3 | D3+A3+D4:3 | D3+A3:3");
    s.on(bed).arp(Strings, 0.40, "D2", 3.0, "0").line(Pad, 0.36, 0, "D3+A3:3 | G3+C4:3 | D3+A3:3 | D3+A3:3 | D3+A3:3 | G3+C4:3 | D3+A3:6 |");
    s.on(drops).line(Flageolet, 0.48, 1, "r:1 G5:2").line(Flageolet, 0.48, 3, "r:1 D6:2").line(Flageolet, 0.48, 5, "r:1 G5:2").line(Flageolet, 0.48, 7, "r:1 A5:2");
    s.on(bass).arp(Upright, 0.46, "D2", 1.0, "0 . .");
    s.on(skins).line(HandDrum, 0.40, 0, &again("C4:2 D4:1 | r:2 D4:.5 D4:.5", 4));
    s.on(tread).drum(BigFrame, 0.56, 1.0, "x..|o..");

    // Somebody lights a lamp: two voices, the oud below and the flute above.
    s.section("lamp", "Gm | Cm6 | D | % | Gm | Ebmaj7 | Cm | D");
    s.on(oud).line(Oud, 0.58, 0, &low.sing("8:1 7:.5 6:.5 5:1 | 5:1 4:2 | 3:1 4:.5 3:.5 2:1 | 3:2 r:1 | 4:1 6:2 | 8:1 7:1 6:1 | 4:.5 3:.5 2:1 0:1 | 1:2 r:1"));
    s.on(ney).line(Ney, 0.50, 0, &high.sing("r:3 | r:1 4:1 5:1 | 5:2 r:1 | r:1 5:.5 6:.5 5:1 | r:3 | r:1 4:.5 5:.5 6:1 | 4:2 r:1 | 3:2 r:1"));
    s.on(bed).pad(Pad, 0.42, 3, "D3").arp(Strings, 0.34, "D2", 3.0, "0");
    s.on(choir).line(Choir, 0.36, 0, "G3+D4:3 | G3+C4:3 | F#3+D4:3 | F#3+D4:3 | G3+D4:3 | G3+Eb4:3 | G3+C4:3 | F#3+D4:3");
    s.on(strum).arp(Oud, 0.42, "D3", 0.5, "0 . 2 . 3 .");
    s.on(bass).arp(Upright, 0.46, "D2", 1.0, "0 2 .");
    s.on(skins).line(HandDrum, 0.44, 0, &again("C4:1 C#4:1.5 D4:.5 | C4:1 C#4:1 D4:.5 D4:.5", 4));
    s.on(tread).drum(BigFrame, 0.52, 1.0, "xo.|x..");

    s.section("still", "D5 | % | % | %");
    s.on(bed).line(Pad, 0.44, 0, &again("D3+A3:6 |", 2)).line(Strings, 0.32, 0, &again("D2:6 |", 2));
    s.on(drops).line(Flageolet, 0.54, 0, "r:1 D6:2 | r:3 | r:2 A5:1 | r:3");
    s.on(tread).line(BigFrame, 0.50, 0, &again("C4:3 | r:3", 2));
    s.on(bass).line(Upright, 0.40, 0, &again("D2:3 | r:2 A2:1", 2));

    parts::edge(&mut s, "D5 | %", 2, 0.7).line(Glass, 0.56, 0, "A5+D6:3 | D6:2 Eb6:.5 D6:.5").line(SeedRattle, 0.46, 0, "D4:1.5 D4:1.5 | D4:1.5 D4:1.5");
    parts::heart(&mut s, 0.25, "X.x...X.x...");
    parts::hunted(&mut s, "D5 | %", 2, 0.35)
        .line(Oud, 0.60, 0, "D3:.5 D3:.25 Eb3 D3:.5 D3:.25 F#3 Eb3:.5 D3 | D3:.5 D3:.25 Eb3 D3:.5 C3:.25 D3 Eb3:.5 D3")
        .line(JawHarp, 0.50, 0, "D2:1 D2:1 D2:1 | D2:1 D2:1 D2:.5 D2:.5");
    parts::drone(&mut s, 2, 0.5).line(Strings, 0.50, 0, "D2+A2:6 |").drum(BigFrame, 0.60, 0.5, "x...o.|x.x...");
    parts::chase(&mut s, 2, 0.4)
        .line(HandDrum, 0.64, 0, "C4:.25 D4 D#4 C4 C#4 C4 D#4 D4 C4 C4 D#4 C#4 | C4:.25 D4 D#4 C4 C#4 C4 D#4 D4 C4 D#4 D#4 C4")
        .drum(BigFrame, 0.70, 0.5, "X..X.x")
        .line(MuteBrass, 0.60, 0, "A3:1 Bb3:2 | A3:1 C4:1 Bb3:1");

    parts::glow(&mut s, "D5 | % | % | %", 4)
        .line(Flageolet, 0.56, 0, "D5:.5 A5:.5 D6:.5 G6:1.5 | r:.5 A5:.5 G6:.5 D6:1.5 | G5:.5 D6:.5 A6:.5 G6:1.5 | r:.5 D6:.5 A6:2")
        .line(Chime, 0.34, 0, "r:1.5 D7:1.5 | r:3 | r:1.5 A6:1.5 | r:3");
    parts::voices(&mut s, 4).line(Choir, 0.36, 0, "D4+D5:6 | | D4+D5:6 |");
    parts::ache(&mut s, "Gm | Cm6/G | Gm | D", 4, 0.65)
        .arp(Strings, 0.40, "D2", 3.0, "0")
        .pad(Pad, 0.40, 3, "D3")
        .line(Duduk, 0.58, 0, "Bb4:1 A4:1 G4:1 | A4:1 G4:.5 Eb4:1.5 | D4:1 G4:1.5 A4:.5 | F#4:1 Eb4:.5 D4:1.5");
    s
}

fn combat() -> Piece {
    let (low, high) = (desert("D4"), desert("D5"));
    let sting = "0! . 0 0 1! . 0 . 0! . 2 . 1! . 0 .";
    let mut s = Piece::new(Music::Combat, 132.0, 4, "Dm");
    s.loops = vec![(4, 36)];
    let riff = s.layer(Layer::new("riff", -4.0).pan(-0.2).hall(0.2));
    let bass = s.layer(Layer::new("bass", -6.0).rate(Low).hall(0.1));
    let frames = s.layer(Layer::new("frames", -3.0).hall(0.2).fade(Danger, -0.4, 0.30));
    let hands = s.layer(Layer::new("hands", -5.0).pan(0.2).hall(0.2).fade(Danger, 0.10, 0.40).fade(Wounded, 1.3, 0.6));
    let bells = s.layer(Layer::new("jingles", -12.0).rate(High).pan(0.35).hall(0.15).fade(Danger, 0.30, 0.60).fade(Wounded, 1.2, 0.5));
    let air = s.layer(Layer::new("air", -9.0).rate(High).pan(0.15).hall(0.25).fade(Danger, 0.05, 0.40));
    let shout = s.layer(Layer::new("shout", 0.0).cell(4).pan(0.1).hall(0.3).fade(Danger, -0.2, 0.35).fade(Wounded, 1.2, 0.5).melody());
    let strings = s.layer(Layer::new("strings", -2.0).cell(4).pan(-0.2).wide(0.5).hall(0.35).fade(Danger, 0.20, 0.50).fade(Wounded, 1.1, 0.5).melody());
    let chords = s.layer(Layer::new("chords", -8.0).rate(Low).wide(0.8).hall(0.4).fade(Danger, -0.4, 0.3));
    let brass = s.layer(Layer::new("low brass", -4.0).rate(Low).pan(0.15).hall(0.3).fade(Danger, 0.40, 0.70));
    let choir = s.layer(Layer::new("choir", -6.0).rate(Low).cell(2).wide(0.8).hall(0.5).fade(Danger, 0.60, 0.90));

    let (doum, tak) = ("X..X..X...x...x.|X..X..X...x.x.xx", "C4:.5 D4:.25 D#4:.5 C#4:.25 D#4:.5 C4:.25 C4 D#4:.5 C#4:.25 C4 D#4:.25 D4");
    let ring = "E4:.5 F4:.25 E4:.25 F4:.5 E4:.5 F4:.25 E4:.25 F4:.5 E4:.5 F4:.5";

    s.section("drums", "D7b9 | % | Cm | D7b9");
    s.on(air).hit(Cymbal, 0.55, 0.0);
    s.on(riff).arp(Oud, 0.74, "D3", 0.25, sting).arp(Spiccato, 0.56, "D3", 0.25, sting);
    s.on(bass).arp(Bass, 0.70, "C2", 0.25, "0! . . 0 . . 0 . . . 0 . 0 . . .");
    s.on(frames).drum(Taiko, 0.88, 0.25, doum).drum(BigFrame, 0.70, 0.25, "X..t..X...t...t.");
    s.on(hands).line(HandDrum, 0.70, 0, &again(tak, 4));
    s.on(bells).line(HandDrum, 0.52, 0, &again(ring, 4));
    s.on(chords).pad(Strings, 0.40, 3, "G3");
    s.on(brass).line(LowBrass, 0.76, 0, "D2+D3:.75 r:3.25 | r:4 | C2+C3:.75 r:3.25 | D2+D3:1.5 r:2.5");

    s.section("shout", "D7b9 | % | Cm | D7b9 | % | Gm | Cm | D7b9");
    let cry = "1:.75 1:.75 5:1.5 4:1 | 3:.75 4:.75 3:.5 2:2 | 0:.75 1:.75 2:.5 4:2 | 3:1.5 2:.5 1:2
        | 1:.75 1:.75 5:1.5 4:1 | 6:.75 5:.75 4:.5 8:2 | 7:.75 6:.75 5:.5 4:1 2:1 | 3:1 2:.5 3:.5 1:2";
    s.on(shout).line(MuteBrass, 0.86, 0, &low.sing(cry));
    s.on(strings).hairpin(0.8, 1.0).line(Strings, 0.66, 0, &high.sing(cry));
    s.on(riff).arp(Oud, 0.70, "D3", 0.25, sting).arp(Spiccato, 0.56, "D3", 0.25, sting);
    s.on(bass).arp(Bass, 0.70, "C2", 0.25, "0! . . 0 . . 0 . . . 0 . 0 . . .");
    s.on(frames).drum(Taiko, 0.88, 0.25, doum).drum(BigFrame, 0.70, 0.25, "X..t..X...t...t.");
    s.on(hands).line(HandDrum, 0.70, 0, &again(tak, 8));
    s.on(bells).line(HandDrum, 0.52, 0, &again(ring, 8));
    s.on(chords).pad(Strings, 0.40, 3, "G3");
    s.on(brass).line(LowBrass, 0.74, 0, "D2+D3:.75 r:3.25 | r:4 | C2+C3:.75 r:3.25 | D2+D3:1.5 r:2.5 | D2+D3:.75 r:3.25 | G2+D3:1.5 r:2.5 | C2+C3:1.5 r:2.5 | D2+D3:1.5 r:2.5");
    s.on(air).swell_out(0.5);

    // Jackals on both sides: the basses ask with the leap of the call, the strings run.
    s.section("jackals", "Gm | % | Ebmaj7 | % | Cm | % | D7b9 | %");
    s.on(air).hit(Cymbal, 0.48, 0.0).swell_out(0.62);
    s.on(shout).line(MuteBrass, 0.80, 0, "r:4 | r:2 D4:.5 G4:.5 A4:.5 Bb4:.5 | r:4 | r:2 Eb4:.5 G4:.5 Bb4:.5 C5:.5 | r:4 | r:2 C4:.5 Eb4:.5 G4:.5 A4:.5 | r:4 | r:2 D4:.5 F#4:.5 A4:.5 C5:.5");
    s.on(strings).line(
        Strings,
        0.72,
        0,
        "r:2 G5:.5 F#5:.5 G5:.5 Bb5:.5 | A5:.75 G5:.75 F#5:.5 D5:2 | r:2 G5:.5 F5:.5 G5:.5 Bb5:.5 | D6:.75 C6:.75 Bb5:.5 G5:2
        | r:2 G5:.5 F#5:.5 G5:.5 A5:.5 | C6:.75 Bb5:.75 A5:.5 G5:2 | r:2 F#5:.5 Eb5:.5 F#5:.5 G5:.5 | A5:.75 G5:.75 F#5:.5 Eb5:1 C5:1",
    );
    s.on(brass).line(LowBrass, 0.80, 0, "G2:1.5 D3:1.5 C3:1 | Bb2:1.5 r:2.5 | Eb2:1.5 Bb2:1.5 Ab2:1 | G2:1.5 r:2.5 | C2:1.5 G2:1.5 F#2:1 | Eb2:1.5 r:2.5 | D2:1.5 A2:1.5 G2:1 | F#2:1.5 Eb2:.5 D2:2");
    s.on(riff).arp(Oud, 0.70, "D3", 0.25, "0! . 1 0! . 2 0! . 1 0! . 2 1! . 0 .").arp(Spiccato, 0.56, "D3", 0.25, "0! . 1 0! . 2 0! . 1 0! . 2 1! . 0 .");
    s.on(bass).arp(Bass, 0.70, "C2", 0.25, "0! . . 0 . . 0 . 0! . . 0 . . 0 .");
    s.on(frames).drum(Taiko, 0.88, 0.25, "X..x..X.X..x..x.").drum(BigFrame, 0.70, 0.25, "X..t..X.X..t..t.");
    s.on(hands).line(HandDrum, 0.70, 0, &again(tak, 8));
    s.on(bells).line(HandDrum, 0.52, 0, &again(ring, 8));
    s.on(chords).pad(Strings, 0.42, 3, "G3");

    // The whole call at full stride, as it sounds over the sand.
    let song = "1:1.5 5:1.5 6:1 | 7:1.5 6:.5 5:2 | 4:1 5:.5 4:.5 3:1 2:1 | 3:3 r:1 | 8:1.5 7:.5 6:1 7:1 | 5:3 r:1
        | 6:1.5 5:.5 4:1 5:1 | 3:3 r:1 | 1:1.5 5:1.5 4:1 | 3:1.5 4:.5 3:1 2:1 | 2:1.5 1:.5 0:1 2:1 | 1:3 r:1";
    s.section("zenith", "D | Am7b5 | Gm | D | Gm | D/F# | Ebmaj7 | D | D7b9 | % | Cm | D7b9");
    s.on(air).hit(Cymbal, 0.60, 0.0).hit(Cymbal, 0.45, 16.0).hit(Cymbal, 0.45, 32.0);
    s.on(strings).line(Strings, 0.84, 0, &high.sing(song));
    s.on(shout).line(MuteBrass, 0.84, 0, &low.sing(song));
    s.on(choir).pad(Choir, 0.50, 3, "A3");
    s.on(brass).line(LowBrass, 0.72, 0, "D2+A2:3 r:1 | A2:3 r:1 | G2+D3:3 r:1 | D2+A2:3 r:1 | G2+D3:3 r:1 | F#2:3 r:1 | Eb2+Bb2:3 r:1 | D2+A2:3 r:1 | D2+D3:.75 r:3.25 | r:4 | C2+C3:1.5 r:2.5 | D2+D3:1.5 r:2.5");
    s.on(riff).arp(Oud, 0.68, "D3", 0.25, sting).arp(Spiccato, 0.56, "D3", 0.25, sting);
    s.on(bass).arp(Bass, 0.72, "C2", 0.25, "0! . . 0 . . 0 . . . 0 . 0 . . .");
    s.on(frames).drum(Taiko, 0.92, 0.25, doum).drum(BigFrame, 0.70, 0.25, "X..t..X...t...t.");
    s.on(hands).line(HandDrum, 0.72, 0, &again(tak, 12));
    s.on(bells).line(HandDrum, 0.52, 0, &again(ring, 12));
    s.on(chords).pad(Strings, 0.38, 3, "G3");

    // Dust in the air: nothing but skins, and then they are there again.
    s.section("dust", "D5 | % | % | D7b9");
    s.on(frames).line(Taiko, 0.92, 0, "C4:4 | r:4 | C4:4 | C4:1 C4:.5 C4:.5 C4:.5 C4:.5 C4:.5 C4:.5").drum(BigFrame, 0.66, 0.5, "x..t..t.");
    s.on(hands).line(HandDrum, 0.70, 0, &again(tak, 4));
    s.on(bells).line(HandDrum, 0.52, 0, &again(ring, 4));
    s.on(riff).line(Oud, 0.66, 0, "D3:.75 D3:.75 Eb3:.5 r:2 | r:4 | D3:.75 D3:.75 Eb3:.5 D3:.75 F#3:.75 Eb3:.5 | D3:.25 D3 D3 D3 Eb3 Eb3 Eb3 Eb3 F#3 F#3 F#3 F#3 G3 G3 A3 A3");
    s.on(bass).line(Bass, 0.66, 0, "D2:4 | r:4 | D2:4 | D2:2 D2:1 D2:1");
    s.on(air).swell_out(0.60);

    parts::fight::edge(&mut s, "D5 | %", 2, 0.5).line(Tremolo, 0.50, 0, "A5+D6:4 | D6:2 Eb6:1 D6:1");
    parts::fight::heart(&mut s, 0.5, "X.x.....");
    parts::fight::ache(&mut s, "D5 | % | % | %", 4, 0.6).line(Choir, 0.50, 0, "D3+A3:16 | | |").line(Duduk, 0.50, 0, "r:2 A4:2 | Bb4:2 A4:2 | G4:2 F#4:1 Eb4:1 | D4:4");
    s
}
