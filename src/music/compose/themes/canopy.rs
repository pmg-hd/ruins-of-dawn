//! The hanging rain: water that falls from leaf to leaf through a giant fig, and vines that climb back up.
//!
//! - Explore (A major pentatonic, 12/8): three drops in twos, two in threes, on a kalimba. One note does not belong, a G, and it opens the door
//!   to C major, where the flutes see the crown. In the middle of the wheel a low reed plays the Dawn motif, one note to the bar.
//! - Temple (A minor, 12/8): the same drops inside the hollow trunk, on a marimba. Now the stranger is the F sharp of the open air.
//! - Combat (A minor, 12/8): two quavers outside are one beat here. The drops become blows, and the song of the crown breaks through.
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

/// Part of a quiet walk that is gone over a long drop.
fn walk(l: Layer) -> Layer {
    parts::calm(l).fade(Peril, 0.7, 0.3)
}

/// The bell pattern under everything that moves here: seven strokes that fit both the twos and the threes.
const BELL: &str = "x.x.xx.x.x.x";

fn explore() -> Piece {
    let verse = "A69 | % | F#m7 | Bm7 | Dmaj7 | G6 | F#m7 | Esus4 | A69 | % | F#m7 | Bm7 | Dmaj9 | G6 | E9sus4 | A69";
    let tune = "A5:2 A5 F#5 E5:3 C#5 | B4:2 C#5:1 E5:3 r:6 | A5:2 A5 F#5 E5:3 F#5 | B5:6 r:3 A5:2 B5:1
        | C#6:2 B5:1 A5:3 F#5:2 A5:1 E5:3 | B5:2 A5:1 G5:6 r:3 | F#5:2 F#5 E5 C#5:3 E5 | B4:6 r:6
        | A5:2 A5 F#5 E5:3 C#5 | B4:2 C#5:1 E5:3 r:6 | A5:2 A5 F#5 E5:3 F#5 | B5:6 r:3 A5:2 B5:1
        | C#6:2 E6:1 C#6:3 A5:2 F#5:1 A5:3 | B5:2 A5:1 G5:6 r:3 | F#5:2 F#5 E5 C#5:3 B4 | A4:9 r:3";
    let crown = "G5:3 E5 D5:2 E5:1 G5:3 | A5:9 r:3 | C6:3 A5 G5:2 A5:1 E5:3 | G5:9 r:3
        | A5:3 C6 E6:2 D6:1 C6:3 | D6:3 C6 A5:6 | G5:2 A5 G5 E5:3 D5 | D5:9 r:3
        | G5:3 E5 D5:2 E5:1 G5:3 | A5:6 C6 | E6:3 D6 C6:2 D6:1 A5:3 | G5:9 r:3
        | A5:3 C6 E6:2 D6:1 E6:3 | D6:6 B5:3 G5 | B5:2 B5 A5 F#5:3 A5 | B5:6 r:6";
    let mut s = Piece::new(Music::Explore, 300.0, 12, "A");
    s.entries = vec![0, 24];
    let bed = s.layer(parts::calm(Layer::new("bed", -9.0).rest().rate(Low).cell(2).wide(0.8).hall(0.55)).fade(Peril, 1.5, 0.2));
    let drops = s.layer(walk(Layer::new("drops", -9.0).rest().rate(Low).cell(4).pan(0.35).hall(0.7)));
    let solo = s.layer(walk(Layer::new("solo", -1.0).cell(4).pan(-0.08).hall(0.45)).fade(Motion, 0.50, 0.20).melody());
    let thumbs = s.layer(walk(Layer::new("thumbs", 0.0).cell(4).pan(-0.1).hall(0.35)).fade(Motion, 0.20, 0.50).pass(0, 2).melody());
    let flute = s.layer(walk(Layer::new("flute", 0.0).cell(4).pan(0.12).hall(0.45)).fade(Motion, 0.20, 0.50).pass(1, 2).melody());
    let high = s.layer(walk(Layer::new("high", 0.0).cell(4).pan(0.10).hall(0.5)).fade(Motion, 0.20, 0.50).melody());
    let answer = s.layer(walk(Layer::new("answer", -5.0).cell(4).pan(0.3).hall(0.55)).fade(Motion, 0.15, 0.45).pass(0, 2));
    let second = s.layer(walk(Layer::new("second", -6.0).rate(Low).cell(4).pan(-0.3).hall(0.5)).fade(Motion, 0.30, 0.60));
    let glitter = s.layer(walk(Layer::new("glitter", -9.0).pan(-0.35).hall(0.4)).fade(Motion, 0.25, 0.55).pass(1, 2));
    let reed = s.layer(walk(Layer::new("reed", -6.0).rate(Low).cell(2).pan(-0.15).hall(0.5)).fade(Motion, 0.10, 0.45));
    let wood = s.layer(walk(Layer::new("wood", -6.0).rate(Low).pan(0.25).hall(0.25)).fade(Motion, 0.10, 0.45));
    let bass = s.layer(walk(Layer::new("bass", -8.0).rate(Low).cell(2).hall(0.15)).fade(Motion, 0.15, 0.50));
    let skins = s.layer(walk(Layer::new("skins", -10.0).hall(0.25)).fade(Motion, 0.35, 0.70));
    let seeds = s.layer(walk(Layer::new("seeds", -15.0).pan(0.4).hall(0.2)).fade(Motion, 0.30, 0.65));
    let run = s.layer(walk(Layer::new("run", -11.0).pan(-0.25).hall(0.2)).fade(Motion, 0.70, 1.0));
    let rain = s.layer(parts::calm(Layer::new("rain", -17.0).cell(4).pan(-0.3).wide(0.6).hall(0.4)));

    // Single drops, and where they will lead is not clear yet.
    s.section("drops", "A69 | % | F#m7 | % | A69 | % | G6 | Esus4");
    s.on(bed).pad(Pad, 0.40, 3, "A3");
    s.on(drops).line(Flageolet, 0.40, 0, "r:9 E6:3 | r:12 | r:3 C#6:9 | r:10 A5:2 | r:12 | r:6 E6:2 F#6:4 | r:12 | r:3 B5:9");
    s.on(solo).line(
        Kalimba,
        0.50,
        0,
        "r:6 A5:2 A5 F#5 | E5:9 r:3 | r:6 A5:2 A5 F#5 | C#5:9 r:3 | r:6 C#6:2 B5:1 A5:3 | F#5:3 E5:6 r:3 | r:6 B5:2 A5:1 G5:3 | E5:9 r:3",
    );
    s.on(thumbs).line(Kalimba, 0.50, 0, "r:6 A5:2 A5 F#5 | E5:9 r:3 | r:12 | r:12 | r:6 C#6:2 B5:1 A5:3 | F#5:3 E5:6 r:3 | r:12 | r:12");
    s.on(flute).line(WoodFlute, 0.50, 0, "r:12 | r:12 | r:6 A5:2 A5 F#5 | C#5:9 r:3 | r:12 | r:12 | r:6 B5:2 A5:1 G5:3 | E5:9 r:3");
    s.on(wood).arp(Marimba, 0.40, "A2", 1.0, "0 . . . 3 . . 2 . . . . | 0 . . . 3 . . 2 . 4 . .");
    s.on(bass).arp(Bass, 0.40, "E1", 6.0, "0 .");
    s.on(seeds).drum(SeedRattle, 0.36, 1.0, "x..o..x..o..");
    s.on(skins).drum(FrameDrum, 0.36, 1.0, "x......o..t.");
    s.on(run).drum(Rim, 0.34, 1.0, BELL);
    s.on(rain).line(RainStick, 0.40, 0, "C4:12");

    s.section("song", verse);
    s.on(bed).pad(Pad, 0.36, 3, "A3");
    s.on(drops).line(Flageolet, 0.36, 1, "r:6 E6:6 | r:12 | r:12 | r:12 | r:9 D6:3 | r:12 | r:6 B5:2 E6:4 | r:12 | r:6 E6:6");
    s.on(solo).line(Kalimba, 0.60, 0, tune).arp(Kalimba, 0.30, "G3", 3.0, "0 . 2 . | 0 . . 1");
    s.on(thumbs).line(Kalimba, 0.74, 0, tune);
    s.on(flute).line(WoodFlute, 0.62, 0, tune);
    s.on(answer)
        .line(WoodFlute, 0.52, 1, "r:6 B5:1 C#6 E6 C#6:3 | r:12 | r:12 | r:12 | r:9 B5:2 D6:1 | r:12 | r:6 E5:2 F#5 E5")
        .line(WoodFlute, 0.52, 9, "r:6 B5:1 C#6 E6 F#6:3 | r:12 | r:12 | r:12 | r:9 D6:2 B5:1 | r:12 | r:3 E6:1 C#6 B5 C#6:3 r:3");
    s.on(second).line(
        WoodFlute,
        0.44,
        0,
        "C#5:6 A4 | A4:9 r:3 | C#5:6 A4 | F#5:6 D5 | F#5:6 C#5 | D5:9 r:3 | A4:6 C#5 | A4:6 r:6
        | C#5:6 A4 | A4:9 r:3 | C#5:6 A4 | F#5:6 D5 | F#5:6 C#5 | D5:9 r:3 | B4:6 F#4 | E4:9 r:3",
    );
    s.on(glitter).arp(Kalimba, 0.40, "E4", 1.0, "4 3 2 4 3 2 5 4 3 5 4 2");
    s.on(wood).arp(Marimba, 0.46, "A2", 1.0, "0 . 3 . 2 4 . 3 . 2 . 4 | 0 . 3 . 2 4 . 3 . 5 4 2");
    s.on(bass).line(
        Bass,
        0.50,
        0,
        "A2:6 E2 | A2:6 E2 | F#2:6 A2:3 C#3 | B2:6 A2:3 F#2 | D2:6 F#2:3 A2 | G2:6 B2:3 D3 | F#2:6 A2 | E2:6 B2:3 E2
        | A2:6 E2 | A2:6 E2 | F#2:6 A2:3 C#3 | B2:6 A2:3 F#2 | D2:6 F#2:3 A2 | G2:6 B2:3 D3 | E2:6 B2 | A2:6 E2:3 E2",
    );
    s.on(skins).drum(FrameDrum, 0.46, 1.0, "x..t..x.ot.t|x..t..x.o.tt");
    s.on(seeds).drum(SeedRattle, 0.42, 1.0, "x.ox.ox.ox.o");
    s.on(run).drum(Rim, 0.40, 1.0, BELL).drum(MidDrum, 0.34, 1.0, "x.....o..x..");

    // The mill: two players turn one wheel, and the reed draws one long breath over it.
    s.section("wheel", "A69 | G6 | A69 | G6 | F#m7 | G6 | Dmaj7 | E9sus4");
    s.on(bed).pad(Pad, 0.36, 3, "A3");
    s.on(reed).line(Chalumeau, 0.56, 0, "A3:12 | B3:12 | C#4:12 | E4:12 | C#4:12 | B3:12 | A3:12 | B3:9 r:3");
    s.on(solo).line(
        Kalimba,
        0.44,
        0,
        "r:1 E5:2 A5 E5 C#5 E5:3 | r:1 D5:2 G5 D5 B4 D5:3 | r:1 E5:2 A5 E5 C#5 E5:3 | r:1 D5:2 G5 D5 B4 D5:3
        | r:1 E5:2 A5 E5 C#5 F#5:3 | r:1 D5:2 B5 G5 D5 G5:3 | r:1 F#5:2 A5 F#5 C#5 D5:3 | r:1 F#5:2 B5 A5 E5 B4:3",
    );
    s.on(high).line(
        Kalimba,
        0.56,
        0,
        "r:1 E5:2 A5 E5 C#5 E5:3 | r:1 D5:2 G5 D5 B4 D5:3 | r:1 E5:2 A5 E5 C#5 E5:3 | r:1 D5:2 G5 D5 B4 D5:3
        | r:1 E5:2 A5 E5 C#5 F#5:3 | r:1 D5:2 B5 G5 D5 G5:3 | r:1 F#5:2 A5 F#5 C#5 D5:3 | r:1 F#5:2 B5 A5 E5 B4:3",
    );
    s.on(wood).arp(Marimba, 0.50, "A2", 1.0, "0 . 2 3 . 2 0 . 2 3 . 4");
    s.on(bass).line(Bass, 0.50, 0, "A2:6 A2 | G2:6 G2 | A2:6 A2 | G2:6 G2 | F#2:6 F#2 | G2:6 B2 | D3:6 A2 | E2:6 B2:3 E2");
    s.on(skins).drum(FrameDrum, 0.46, 1.0, "x.t..tx.t.t.");
    s.on(seeds).drum(SeedRattle, 0.42, 1.0, "x.ox.ox.ox.o");
    s.on(run).drum(Rim, 0.42, 1.0, BELL).drum(MidDrum, 0.36, 1.0, "x..x..o..x..");
    s.on(answer).line(WoodFlute, 0.46, 3, "r:9 E6:1 F#6 E6 | r:12 | r:12 | r:12 | r:6 B5:2 C#6 E6");
    s.on(drops).line(Flageolet, 0.34, 1, "r:12 | r:12 | r:9 B5:3 | r:12 | r:12 | r:12 | r:6 E6");

    // The G was the way out: from here one sees over the trees.
    s.section("crown", "C69 | % | Am7 | % | Fmaj7 | Dm7 | C69 | G9sus4 | C69 | Am7 | % | Em7 | Fmaj7 | G6 | Bm7 | E9sus4");
    s.on(bed).hairpin(0.9, 1.15).pad(Pad, 0.40, 4, "A3");
    s.on(solo).line(Kalimba, 0.56, 0, crown).arp(Kalimba, 0.28, "G3", 6.0, "0 2");
    s.on(high).hairpin(0.85, 1.0).line(WoodFlute, 0.66, 0, crown);
    s.on(second).line(
        WoodFlute,
        0.50,
        0,
        "E5:6 C5 | E5:9 r:3 | E5:6 C5 | C5:9 r:3 | F5:3 A5 C6:2 A5:1 A5:3 | F5:6 D5 | E5:6 C5 | C5:6 A4
        | E5:6 C5 | E5:6 G5 | C6:6 E5 | E5:6 D5 | F5:3 A5 C6:2 A5:1 C6:3 | B5:6 G5 | F#5:6 D5 | F#5:6 r:6",
    );
    s.on(wood).arp(Marimba, 0.48, "G2", 1.0, "0 2 4 3 5 4 6 5 4 3 4 2");
    s.on(bass).line(
        Bass,
        0.50,
        0,
        "C3:6 G2 | C3:6 B2 | A2:6 E2 | A2:6 G2 | F2:6 C3 | D3:6 A2 | C3:6 G2 | G2:6 D3:3 B2
        | C3:6 G2 | A2:6 E2 | A2:6 C3:3 A2 | E2:6 B2 | F2:6 C3:3 A2 | G2:6 D3 | B2:6 F#2 | E2:6 B2:3 E2",
    );
    s.on(skins).drum(FrameDrum, 0.44, 1.0, "x....tx..t..");
    s.on(seeds).drum(SeedRattle, 0.40, 1.0, "x.ox.ox.ox.o");
    s.on(run).drum(Rim, 0.34, 1.0, BELL).drum(MidDrum, 0.34, 1.0, "x.....o.....");
    s.on(reed).line(Chalumeau, 0.46, 8, "G3:12 | C4:6 B3 | A3:12 | B3:12 | C4:12 | D4:12 | D4:12 | B3:9 r:3");
    s.on(drops).line(Flageolet, 0.36, 1, "r:9 E6:3 | r:12 | r:9 D6:3 | r:12 | r:12 | r:12 | r:6 A5:3 D6 | r:12 | r:12 | r:12 | r:9 B5:3 | r:12 | r:12 | r:12 | r:6 E6");
    s.on(rain).line(RainStick, 0.34, 0, "C4:12");

    // Home again in the shade: the same tune starts from the minor side, with more turns in it.
    let adorned = "A5:1 B5 A5:2 F#5 E5:2 F#5:1 C#5:3 | B4:1 C#5 E5 E5:3 r:6 | A5:1 B5 A5:2 F#5 E5:2 C#5:1 F#5:3 | B5:3 A5:1 B5 C#6 B5:3 A5:2 B5:1
        | C#6:2 B5:1 A5:2 B5:1 F#5:2 A5:1 E5:3 | B5:1 A5 B5 G5:6 r:3 | F#5:2 F#5 E5 C#5:2 B4:1 C#5:2 E5:1 | B4:6 r:6
        | A5:2 A5 F#5 E5:2 F#5:1 C#5:3 | B4:1 C#5 E5 E5:3 r:6 | A5:2 A5 F#5 E5:1 F#5 E5 F#5:3 | B5:6 r:3 A5:1 B5 C#6
        | E6:3 C#6:2 B5:1 A5:2 F#5:1 A5:3 | B5:1 A5 B5 G5:6 r:3 | F#5:2 F#5 E5 C#5:2 E5:1 B4:3 | A4:9 r:3";
    s.section(
        "shade",
        "F#m7 | E9sus4 | Dmaj7 | Bm7 | Dmaj7 | G6 | F#m7 | Esus4 | A69 | % | F#m7 | Bm7 | Dmaj9 | G6 | E9sus4 | A69",
    );
    s.on(bed).pad(Pad, 0.36, 3, "A3");
    s.on(solo).line(Kalimba, 0.56, 0, adorned).arp(Kalimba, 0.28, "G3", 6.0, "0 2");
    s.on(thumbs).line(Kalimba, 0.72, 0, adorned).octave(-1).line(Marimba, 0.46, 0, adorned);
    s.on(flute).line(WoodFlute, 0.62, 0, adorned);
    s.on(reed).line(
        Chalumeau,
        0.48,
        0,
        "A3:12 | B3:12 | A3:12 | F#3:12 | A3:12 | B3:12 | A3:6 C#4 | B3:9 r:3 | C#4:12 | E4:6 C#4 | A3:12 | D4:6 B3 | A3:12 | D4:6 B3 | A3:6 B3 | C#4:9 r:3",
    );
    s.on(answer).line(WoodFlute, 0.50, 1, "r:6 E6:1 C#6 B5 E6:3 | r:12 | r:12 | r:12 | r:9 D6:1 E6 D6 | r:12 | r:6 E5:2 F#5 E5");
    s.on(answer).line(WoodFlute, 0.50, 9, "r:6 E6:1 F#6 E6 C#6:3 | r:12 | r:12 | r:12 | r:9 B5:1 D6 E6 | r:12 | r:3 E6:1 C#6 B5 A5:3 r:3");
    s.on(glitter).arp(Kalimba, 0.40, "E4", 1.0, ". 4 . 3 . 5 . 4 . 3 . 2");
    s.on(wood).arp(Marimba, 0.46, "A2", 1.0, "0 . 3 . 2 4 . 3 . 2 . 4 | 0 . 3 . 2 4 . 3 . 5 4 2");
    s.on(bass).line(
        Bass,
        0.50,
        0,
        "F#2:6 A2 | E2:6 B2 | D2:6 A2 | B2:6 F#2 | D2:6 F#2:3 A2 | G2:6 B2:3 D3 | F#2:6 A2 | E2:6 B2:3 E2
        | A2:6 E2 | A2:6 E2 | F#2:6 A2:3 C#3 | B2:6 A2:3 F#2 | D2:6 F#2:3 A2 | G2:6 B2:3 D3 | E2:6 B2 | A2:6 E2:3 E2",
    );
    s.on(skins).drum(FrameDrum, 0.46, 1.0, "x..t..x.ot.t|x..t..x.o.tt");
    s.on(seeds).drum(SeedRattle, 0.42, 1.0, "x.ox.ox.ox.o");
    s.on(run).drum(Rim, 0.40, 1.0, BELL).drum(MidDrum, 0.34, 1.0, "x.....o..x..");

    // Mist. Almost nothing, and long enough to hear the forest itself.
    s.section("mist", "A69 | % | Dmaj7/A | % | G6 | % | A69 | E9sus4");
    s.on(bed).hairpin(1.0, 0.7).pad(Pad, 0.36, 3, "A3");
    s.on(drops).line(Flageolet, 0.38, 0, "r:6 A5:6 | r:12 | r:9 F#6:3 | r:12 | r:6 D6:6 | r:12 | r:12 | r:6 B5:2 E6:4");
    s.on(solo).line(WoodFlute, 0.40, 0, "r:12 | r:6 C#5:2 B4:1 E5:3 | F#5:9 r:3 | r:12 | r:6 B4:2 A4:1 D5:3 | G4:9 r:3 | r:12 | r:12");
    s.on(high).line(WoodFlute, 0.46, 0, "r:12 | r:6 C#5:2 B4:1 E5:3 | F#5:9 r:3 | r:12 | r:6 B4:2 A4:1 D5:3 | G4:9 r:3 | r:12 | r:12");
    s.on(wood).arp(Marimba, 0.38, "A2", 1.0, "0 . . . 3 . . 2 . . . . | 0 . . . 3 . . 2 . 4 . .");
    s.on(bass).arp(Bass, 0.40, "E1", 6.0, "0 .");
    s.on(seeds).drum(SeedRattle, 0.36, 1.0, "x..o..x..o..");
    s.on(rain).line(RainStick, 0.44, 0, "C4:12");

    moods(&mut s, 0.3);
    s
}

/// What the forest adds when something happens. `A` and `E` fit nearly every chord of both calm pieces.
fn moods(s: &mut Piece, hall: f32) {
    // Insects, high up and too close together.
    parts::edge(s, "A5 | %", 2, 0.45)
        .line(Marimba, 0.44, 0, "E6:.5 B6 E6 B6 E6 B6 E6 B6 E6 B6 E6 B6 E6 B6 E6 B6 E6 B6 E6 B6 E6 B6 E6 B6 | D6:.5 A6 D6 A6 D6 A6 D6 A6 D6 A6 D6 A6 D6 A6 D6 A6 D6 A6 D6 A6 D6 A6 D6 A6")
        .line(Tremolo, 0.44, 0, "A5+E6:12 | A5+D6:12")
        .line(SeedRattle, 0.40, 0, "D4:3 D4 D4 D4 | D4:3 D4 D4 D4");
    parts::heart(s, 1.0, "X..x........");

    // Steps on the roots, five and seven quavers long.
    parts::hunted(s, "Am | %", 1, hall)
        .line(Marimba, 0.60, 0, "A2:1 A2 C3 A2 E3 A2:2 D3:1 C3 A2 G2:2 | A2:1 A2 C3 A2 E3 A2:2 D3:1 Eb3 D3 C3:2")
        .line(Pizzicato, 0.46, 0, "A2:5 A2:7 | A2:5 A2:7");
    parts::drone(s, 2, 0.4).line(Chalumeau, 0.50, 0, "A2+E3:23 r:1").drum(Taiko, 0.34, 1.0, "x....o......");
    parts::chase(s, 2, hall)
        .drum(MidDrum, 0.52, 1.0, "x.xo.xx.xo.x")
        .drum(Rim, 0.44, 1.0, BELL)
        .drum(Taiko, 0.56, 1.0, "X......x....")
        .line(WoodFlute, 0.66, 0, "E5:1 G5 A5:4 r:6 | E5:1 G5 A5:2 C6:1 A5 D5:6");

    parts::glow(s, "A5 | % | % | %", 4)
        .line(Flageolet, 0.50, 0, "A5:2 E6 A5 B5:3 E6 | A5:2 E6 A6 E6:3 B5 | D6:2 A5 E6 A5:3 D6 | E6:2 A6 B6 E6:6")
        .line(Kalimba, 0.40, 0, "r:1 A5:2 E5 A5 E5:5 | r:1 A5:2 E5 B5 E5:5 | r:1 A5:2 D5 A5 E5:5 | r:1 B5:2 E5 A5 E5:5");
    parts::voices(s, 2).line(Choir, 0.38, 0, "A3+E4+A4:24 | %24".split(" | ").next().unwrap_or_default());

    // One flute that has lost its company.
    parts::ache(s, "Am | % | F | % | Dm | % | E7sus4 | %", 4, 0.55)
        .pad(Pad, 0.42, 3, "C3")
        .line(Chalumeau, 0.60, 0, "r:6 A4:2 A4 G4 | E4:9 r:3 | r:6 A4:2 G4 E4 | C4:9 r:3 | r:6 F4:2 F4 E4 | D4:9 r:3 | r:6 E4:2 D4 B3 | E4:9 r:3");
}
