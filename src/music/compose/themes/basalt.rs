//! The forge of black glass above the caldera: the island is an organ. A bellows breathes through the stone, the columns are its pipes, and what
//! is under the lid stays there until the fight.
//!
//! - Explore (C minor with a sharp fourth, 10/8 as 3+3+2+2): a tune that leaps up a fifth and then leans on the note below it. On the cold
//!   side of the island the sharp fourth gives way and strings sing in E flat.
//! - Temple (5/4, two beats there for three quarters of a bar here): the organ plays the tune itself; in front of the lens the same leap
//!   stands in C lydian.
//! - Combat (10/8, a quarter faster): the lid is off.
//!
//! The Dawn motif lies in the embers, one bowed plate for each bar.
use super::Suite;
use crate::{
    music::{
        bank::{Axis::*, Rate::*},
        compose::{
            band::Inst::{self, *},
            parts,
            score::{Layer, Note, Piece},
        },
    },
    types::Music,
};

pub fn suite() -> Suite {
    Suite::new([explore(), temple(), combat()])
}

/// Close chords of three notes, none below E flat 3, that the bellows press and let go: `x` presses, `_` holds, `.` breathes. Rich chords leave
/// their root to the bass.
fn press(s: &mut Piece, layer: usize, vel: f32, pattern: &str) {
    let &(_, bar, bars) = s.sections.last().expect("a section");
    let steps: Vec<char> = pattern.chars().filter(|c| !matches!(c, ' ' | '|')).collect();
    for i in (0..(bars * s.meter) as usize).filter(|i| steps[i % steps.len()] == 'x') {
        let at = (bar * s.meter) as f32 + i as f32;
        let chord = s.chords.iter().rev().find(|c| c.at <= at).expect("a chord");
        let tones = if chord.tones.len() > 3 { &chord.tones[1..] } else { &chord.tones[..] };
        let len = 1 + steps.iter().cycle().skip(i % steps.len() + 1).take_while(|c| **c == '_').count();
        let keys: Vec<u8> = (51..).filter(|k| tones.contains(&(k % 12))).take(3).collect();
        s.layers[layer].notes.extend(keys.iter().map(|&key| Note { at, len: len as f32, key, vel, inst: Organ }));
    }
}

/// A line of two bars, over and over until the section ends. It reaches the strokes of a drum that have no letter.
fn groove(s: &mut Piece, inst: Inst, vel: f32, line: &str) {
    let bars = s.sections.last().expect("a section").2;
    s.line(inst, vel, 0, &vec![line; bars as usize / 2].join(" | "));
}

const FORGE: &str = "Cm | Cm/Eb | Abmaj7/C | Gm/Bb | Abmaj7 | Ab7 | Cm/G | Cm | Ebmaj7 | Eb/G | Eb6 | Gm | Ab | Ab7 | Gm | Cm";
const TUNE: &str = "C4:3 G4:5 F#4:2 | G4:3 Eb4:3 r:4 | C4:3 G4:5 Ab4:2 | Bb4:3 G4:5 r:2 | C5:3 Bb4:3 Ab4:2 G4:2 | F#4:6 Eb4:2 F#4:2 | G4:3 Eb4:3 D4:2 Eb4:2 | C4:7 r:3
    | Eb4:3 Bb4:5 Ab4:2 | Bb4:3 G4:3 r:4 | Eb4:3 Bb4:5 C5:2 | D5:3 Bb4:5 r:2 | Eb5:3 D5:3 C5:2 Bb4:2 | Ab4:6 F#4:2 Ab4:2 | G4:3 Bb4:3 G4:2 D4:2 | C4:7 r:3";
/// The way along the sea, where the water cools the glass.
const SEA: &str = "Abmaj7 | Eb/G | Fm7 | Bb | Abmaj7 | Bb/F | Cm7 | G | Abmaj7 | Eb/G | Fm7 | Bb | Abmaj7 | Bb/F | G7sus4 | G";
const COLD: &str = "C5:3 Eb5:5 D5:2 | Bb4:6 G4:4 | Ab4:3 C5:5 Ab4:2 | Bb4:7 r:3 | C5:3 Eb5:5 G5:2 | F5:6 D5:4 | Eb5:3 D5:3 C5:4 | B4:7 r:3
    | C5:3 Eb5:5 D5:2 | Bb4:6 G4:4 | Ab4:3 C5:3 F5:4 | D5:7 r:3 | Eb5:3 F5:3 G5:4 | Bb5:6 Ab5:4 | G5:3 F5:3 D5:4 | B4:7 r:3";

fn explore() -> Piece {
    let quiet = |l: Layer| parts::calm(l).fade(Peril, 0.7, 0.3);
    let mut s = Piece::new(Music::Explore, 232.0, 10, "Cm");
    s.entries = vec![0, 8, 32];
    let breath = s.layer(parts::calm(Layer::new("breath", -8.0).rest().rate(Low).cell(2).wide(0.6).hall(0.55)).fade(Peril, 1.5, 0.2));
    let steam = s.layer(parts::calm(Layer::new("steam", -18.0).rest().cell(4).pan(0.45).hall(0.6)));
    let plate = s.layer(parts::calm(Layer::new("plate", -11.0).rate(Low).cell(4).pan(-0.35).hall(0.7)));
    let solo = s.layer(quiet(Layer::new("solo", -1.0).cell(4).pan(0.1).hall(0.6)).fade(Motion, 0.50, 0.20).pass(0, 2).melody());
    let horns = s.layer(quiet(Layer::new("horns", 0.0).cell(4).pan(0.1).hall(0.4)).fade(Motion, 0.20, 0.50).pass(0, 2).melody());
    let under = s.layer(quiet(Layer::new("under", -6.0).rate(Low).cell(4).pan(-0.1).hall(0.35)).fade(Motion, 0.20, 0.50).pass(0, 2));
    let pipes = s.layer(quiet(Layer::new("pipes", -1.0).cell(4).pan(-0.1).hall(0.5)).pass(1, 2).melody());
    let cold = s.layer(quiet(Layer::new("cold", -1.0).cell(4).wide(0.3).hall(0.5)).pass(0, 2).melody());
    let glass = s.layer(quiet(Layer::new("glass", -1.0).rate(Low).cell(4).pan(0.15).hall(0.6)).pass(1, 2).melody());
    let bells = s.layer(quiet(Layer::new("bells", -11.0).rate(Low).cell(4).pan(0.35).hall(0.75)));
    let bass = s.layer(parts::calm(Layer::new("bass", -5.0).rate(Low).hall(0.12)).fade(Motion, 0.05, 0.35).fade(Peril, 0.8, 0.4));
    let skins = s.layer(quiet(Layer::new("skins", -7.0).rate(Low).cell(2).hall(0.3)).fade(Motion, 0.15, 0.50));
    let motor = s.layer(quiet(Layer::new("motor", -9.0).pan(-0.25).hall(0.25)).fade(Motion, 0.35, 0.70));
    let anvil = s.layer(quiet(Layer::new("anvil", -10.0).cell(2).pan(0.25).hall(0.4)).fade(Motion, 0.45, 0.80));
    let sparks = s.layer(quiet(Layer::new("sparks", -13.0).pan(0.35).hall(0.2)).fade(Motion, 0.70, 1.0));
    let choir = s.layer(quiet(Layer::new("choir", -6.0).rate(Low).cell(4).wide(0.6).hall(0.5)).fade(Motion, 0.25, 0.55));

    let vents = "r:10 | r:6 C#4:4 | r:10 | r:10";
    let bellows = "x _ _ _ _ _ _ . . . | x _ _ _ _ . . . . .";
    let work = |s: &mut Piece, vel: f32| {
        groove(s.on(skins), BigFrame, vel, "C4:3 C#4:3 C4:2 C#4:2 | C4:6 C#4:2 C#4:2");
        s.on(motor).arp(Spiccato, 0.9 * vel, "C3", 1.0, "0! 0 0 2 0 0 1 0 2 0");
        s.on(anvil).drum(Anvil, 0.8 * vel, 1.0, "......X.t.|...x....X.");
        s.on(sparks).drum(Rim, 0.7 * vel, 1.0, "..x..x.x.x").drum(HighDrum, 0.5 * vel, 1.0, "...o..o.o.");
    };
    let line = "0! . . 0 . . 2 . 1 .";

    s.section("strand", "Cm | % | D7b5/C | % | Cm | % | Ab/C | Gm/Bb");
    press(&mut s, breath, 0.42, bellows);
    s.on(steam).line(RainStick, 0.40, 0, &format!("{vents} | {vents}"));
    s.on(plate).line(BowedMetal, 0.44, 0, "G3:20 | r:20 | C4:20");
    s.on(solo).line(Horn, 0.42, 2, "r:10 | r:6 C4:2 D4:2 | G4:5 F#4:5 | G4:7 r:3");
    s.on(horns).line(Horn, 0.46, 2, "r:10 | r:6 C4:2 D4:2 | G4:5 F#4:5 | G4:7 r:3");
    s.on(pipes).line(Organ, 0.58, 2, "r:10 | r:6 C4:2 D4:2 | G4:5 F#4:5 | G4:7 r:3");
    s.on(bass).arp(Bass, 0.50, "G1", 1.0, "0 . . . . . . . . . | . . . . . . 0 . 0 .");
    work(&mut s, 0.40);

    s.section("forge", FORGE);
    press(&mut s, breath, 0.38, bellows);
    s.on(steam).line(RainStick, 0.40, 0, &[vents; 4].join(" | "));
    s.on(solo).line(Horn, 0.44, 0, TUNE);
    s.on(horns).line(Horn, 0.62, 0, TUNE);
    s.on(under).octave(-1).line(LowBrass, 0.46, 0, &TUNE.replace("Eb5:3 D5:3 C5:2 Bb4:2", "C5:3 C5:3 Ab4:2 Ab4:2").replace("D5:3 Bb4:5", "Bb4:3 G4:5"));
    s.on(pipes).line(Organ, 0.62, 0, TUNE);
    s.on(plate).line(BowedMetal, 0.40, 3, "G3:10").line(BowedMetal, 0.40, 7, "C4:10").line(BowedMetal, 0.40, 11, "G3:10").line(BowedMetal, 0.40, 15, "C4:10");
    s.on(bass).arp(Bass, 0.60, "G1", 1.0, line);
    work(&mut s, 0.48);

    s.section("hammers", "Cm | % | Ab | D7b5 | Cm | % | Ab | Gm");
    press(&mut s, breath, 0.42, bellows);
    s.on(steam).line(RainStick, 0.44, 0, &format!("{vents} | {vents}"));
    s.on(plate).line(BowedMetal, 0.44, 0, "C4:20 | r:20 | G3:20");
    s.on(choir).line(
        LowBrass,
        0.50,
        0,
        "C3:3 r:3 Eb3:2 F#3:2 | G3:6 r:4 | Ab3:3 r:3 G3:2 Eb3:2 | F#3:6 D3:4 | C3:3 r:3 Eb3:2 F#3:2 | G3:6 r:4 | Ab3:3 r:3 C4:2 Ab3:2 | G3:6 D3:4",
    );
    s.on(bells).line(TubularBell, 0.40, 1, "r:6 C5:4").line(TubularBell, 0.40, 5, "r:6 G4:4");
    s.on(bass).arp(Bass, 0.64, "G1", 1.0, line);
    work(&mut s, 0.52);

    s.section("sea", SEA);
    s.on(breath).hairpin(0.9, 1.1);
    press(&mut s, breath, 0.38, "x _ _ _ _ _ _ _ _ .");
    s.on(cold).line(Strings, 0.58, 0, COLD);
    s.on(glass).line(Glass, 0.60, 0, COLD);
    s.on(bells).line(TubularBell, 0.34, 3, "r:6 D5:4").line(TubularBell, 0.34, 7, "r:6 G4:4").line(TubularBell, 0.34, 11, "r:6 D5:4");
    s.on(choir).line(
        Choir,
        0.38,
        0,
        "Eb3+Ab3:10 | Eb3+G3:10 | F3+Ab3:10 | F3+Bb3:10 | Eb3+Ab3:10 | D3+Bb3:10 | Eb3+G3:10 | D3+G3:10
        | Eb3+Ab3:10 | Eb3+G3:10 | F3+Ab3:10 | F3+Bb3:10 | Eb3+C4:10 | F3+D4:10 | F3+C4:10 | D3+B3:10",
    );
    s.on(bass).arp(Bass, 0.54, "G1", 1.0, "0 . . . . . 2 . . .");
    // No iron here: water runs over the skins.
    groove(s.on(skins), BigFrame, 0.42, "C4:6 C#4:4 | C4:6 C#4:2 C#4:2");
    s.on(motor).arp(Harp, 0.44, "C3", 1.0, "0 . 2 3 . 4 5 . 4 .");
    s.on(sparks).drum(SeedRattle, 0.40, 1.0, "..x..T.x.T");

    s.section("embers", "Cm | D7b5/C | Cm | Gm | Cm | D7b5/C | Cm | %");
    s.on(breath).hairpin(0.8, 0.7);
    press(&mut s, breath, 0.36, "x _ _ _ _ _ _ . . .");
    s.on(steam).line(RainStick, 0.44, 0, &format!("{vents} | {vents}"));
    s.on(plate).line(BowedMetal, 0.50, 0, "C4:10 | D4:10 | Eb4:10 | G4:10 | Eb4:10 | D4:10 | C4:20");
    s.on(bells).line(TubularBell, 0.38, 0, "C5:10").line(TubularBell, 0.34, 6, "G4:10");
    s.on(bass).arp(Bass, 0.48, "G1", 1.0, "0 . . . . . . . . . | . . . . . . 0 . 0 .");
    groove(s.on(skins), BigFrame, 0.36, "C4:10 | r:6 C#4:2 C#4:2");
    s.on(anvil).drum(Anvil, 0.34, 1.0, "......x.t.|..........");

    s.section("power", "Cm | Cm/Eb | Abmaj7/C | Gm/Bb | Abmaj7 | Ab7 | Cm/G | Cm | Ebmaj7 | Eb/G | Eb6 | Gm | Ab | Ab7 | D7b5 | Cm");
    press(&mut s, breath, 0.40, bellows);
    s.on(steam).line(RainStick, 0.40, 0, &[vents; 4].join(" | "));
    let held = "C4:3 G4:5 F#4:2 | G4:3 Eb4:3 r:4 | C4:3 G4:5 Ab4:2 | Bb4:3 G4:5 r:2 | C5:3 Bb4:3 Ab4:2 G4:2 | F#4:6 Eb4:2 F#4:2 | G4:3 Eb4:3 D4:2 Eb4:2 | C4:7 r:3
        | Eb4:3 Bb4:5 Ab4:2 | Bb4:3 G4:3 r:4 | Eb4:3 Bb4:5 C5:2 | D5:3 Bb4:3 D5:4 | Eb5:6 D5:2 C5:2 | Ab4:3 C5:3 Eb5:4 | D5:3 C5:3 Ab4:2 F#4:2 | G4:3 Eb4:3 C4:4";
    s.on(solo).line(Horn, 0.46, 0, held);
    s.on(horns).line(Horn, 0.66, 0, held);
    s.on(under).octave(-1).line(
        LowBrass,
        0.50,
        0,
        &held.replace("D5:3 Bb4:3 D5:4 | Eb5:6 D5:2 C5:2 | Ab4:3 C5:3 Eb5:4 | D5:3 C5:3", "Bb4:3 G4:3 Bb4:4 | C5:6 Ab4:2 Ab4:2 | F#4:3 Ab4:3 C5:4 | C5:3 Ab4:3"),
    );
    s.on(pipes).line(Organ, 0.64, 0, held);
    s.on(plate).line(BowedMetal, 0.40, 3, "G3:10").line(BowedMetal, 0.40, 7, "C4:10").line(BowedMetal, 0.40, 11, "G3:10").line(BowedMetal, 0.40, 15, "C4:10");
    s.on(choir).hairpin(0.7, 1.15).line(
        Choir,
        0.42,
        0,
        "Eb3+G3:10 | G3+C4:10 | Eb3+Ab3:10 | D3+G3:10 | Eb3+Ab3:10 | F#3+C4:10 | Eb3+G3:10 | Eb3+G3:10
        | G3+Bb3:10 | G3+Bb3:10 | G3+C4:10 | G3+D4:10 | Ab3+Eb4:10 | F#3+C4:10 | F#3+D4:10 | Eb3+C4:10",
    );
    s.on(bass).arp(Bass, 0.64, "G1", 1.0, line);
    work(&mut s, 0.54);

    // High over the lip the plates sing, and something below beats against the stone.
    let over = "C5 | % | % | %";
    parts::edge(&mut s, over, 2, 0.6).line(Tremolo, 0.46, 0, "G5+C6:10 | F#5+C6:10 | G5+C6:10 | Ab5+C6:10").line(BowedMetal, 0.40, 0, "C5:20 | F#5:20");
    parts::heart(&mut s, 0.5, "X.x.................");
    parts::hunted(&mut s, over, 2, 0.3)
        .line(
            Spiccato,
            0.56,
            0,
            "C3:1 C3 C3 Eb3 C3 C3 F#3 C3 Eb3 C3 | C3:1 C3 C3 Eb3 C3 C3 G3 F#3 Eb3 D3 | C3:1 C3 C3 Eb3 C3 C3 F#3 C3 Eb3 C3 | C3:1 C3 C3 Ab3 C3 C3 G3 F#3 Eb3 D3",
        )
        .line(Anvil, 0.30, 0, "r:6 D4:4 | r:10 | r:6 D4:4 | r:8 D4:2");
    parts::drone(&mut s, 2, 0.5).line(LowBrass, 0.38, 0, "C2+G2:16 r:4 | C2+G2:16 r:4").line(BigFrame, 0.50, 0, "C4:3 C4:7 | r:6 C4:4 | C4:3 C4:7 | r:6 C4:4");
    parts::chase(&mut s, 2, 0.3)
        .drum(Anvil, 0.56, 1.0, "...X..X.t.|...X..X.X.")
        .drum(MidDrum, 0.52, 1.0, "x.ox.ox.xo|x.ox.ox.xx")
        .line(Brass, 0.60, 0, "r:10 | C4:3 C4:3 F#4:4 | r:10 | C4:3 Eb4:3 Db4:4");
    parts::glow(&mut s, "C5 | % | % | % | % | % | % | %", 4).line(
        Chime,
        0.42,
        0,
        "C6:3 D6:3 G6:4 | r:10 | r:3 C6:3 D6:4 | Ab6:6 r:4 | C6:3 D6:3 G6:4 | r:10 | r:3 G6:3 D6:4 | C7:6 r:4",
    );
    parts::voices(&mut s, 4).line(Glass, 0.44, 0, "C4+C5:40").line(Choir, 0.36, 4, "C4+C5:40");
    parts::ache(&mut s, "Cm | % | Ab/C | % | D7b5/C | % | Gm/Bb | %", 4, 0.5)
        .line(Strings, 0.36, 0, "C2+G2:20 | C2+Ab2:20 | C2+F#2:20 | Bb1+G2:20")
        .line(Duduk, 0.56, 0, "r:3 G4:3 F#4:4 | G4:3 Eb4:5 r:2 | r:3 Ab4:3 G4:4 | Eb4:8 r:2 | r:3 F#4:3 Eb4:2 D4:2 | F#4:3 D4:5 r:2 | r:3 D4:3 Eb4:2 D4:2 | Bb3:8 r:2");
    s
}

fn temple() -> Piece {
    let quiet = |l: Layer| parts::calm(l).fade(Peril, 0.8, 0.4);
    let mut s = Piece::new(Music::Temple, 232.0 / 3.0, 5, "Cm");
    let breath = s.layer(parts::calm(Layer::new("breath", -7.0).rest().rate(Low).cell(2).wide(0.7).hall(0.7)).fade(Peril, 1.5, 0.2));
    let plate = s.layer(parts::calm(Layer::new("plate", -11.0).rest().rate(Low).cell(4).pan(-0.35).hall(0.8)));
    let bells = s.layer(parts::calm(Layer::new("bells", -9.0).rate(Low).cell(4).pan(0.35).hall(0.8)));
    let pipes = s.layer(quiet(Layer::new("pipes", 0.0).cell(4).pan(-0.1).hall(0.6)).pass(0, 2).melody());
    let glass = s.layer(quiet(Layer::new("glass", 0.0).rate(Low).cell(4).pan(0.1).hall(0.6)).pass(1, 2).melody());
    let bass = s.layer(quiet(Layer::new("bass", -6.0).rate(Low).cell(2).hall(0.2)).fade(Motion, 0.10, 0.45));
    let drops = s.layer(quiet(Layer::new("drops", -9.0).rate(Low).cell(2).pan(0.3).hall(0.6)).fade(Motion, 0.20, 0.55));
    let skins = s.layer(quiet(Layer::new("skins", -7.0).cell(2).hall(0.45)).fade(Motion, 0.40, 0.75));
    let low = s.layer(quiet(Layer::new("low", -7.0).rate(Low).cell(4).pan(0.15).hall(0.5)).fade(Motion, 0.45, 0.80));
    let choir = s.layer(parts::calm(Layer::new("choir", -7.0).rate(Low).cell(2).wide(0.7).hall(0.7)).fade(Motion, 0.55, 0.90));
    s.also(choir, |l| parts::calm(l).fade(Motion, 0.85, 0.55).fade(Wonder, 0.10, 0.50));

    let work = |s: &mut Piece| {
        s.on(skins).drum(BigFrame, 0.50, 0.5, "x.....t...|x...t.t...").drum(Anvil, 0.28, 0.5, ".......t..|..........");
    };
    let drip = "0 . . 3 . . 2 . 4 . | . . 3 . . 5 . . 4 .";

    s.section("doors", "Cm | D7b5/C | Cm | Gm/Bb");
    s.on(breath).pad(Choir, 0.36, 3, "G3").arp(Organ, 0.40, "C2", 1.0, "0 _ _ _ .");
    s.on(plate).line(BowedMetal, 0.46, 0, "G3:5 | r:5 | C4:5 | r:5");
    s.on(bells).line(TubularBell, 0.44, 0, "C5:5 | r:5 | r:3 G4:2 | r:5");
    s.on(bass).arp(Bass, 0.48, "G1", 0.5, "0 . . . . . . . 0 .");
    s.on(drops).arp(Flageolet, 0.42, "C4", 0.5, drip);
    work(&mut s);

    s.section("pipes", "Cm | Cm/Eb | Abmaj7/C | Gm/Bb | Abmaj7 | Ab7 | Gm | C | Ebmaj7 | Eb/G | Ebmaj7 | Gm | Ab | D7b5 | Gm | Cm");
    let song = "C5:1 G5:3 F#5:1 | G5:2 Eb5:2 r:1 | C5:1 G5:3 Ab5:1 | Bb5:2 G5:2 r:1 | C6:2 Bb5:1 Ab5:1 G5:1 | F#5:3 Eb5:2 | G5:2 D5:2 Bb4:1 | C5:4 r:1
        | Eb5:1 Bb5:3 Ab5:1 | Bb5:2 G5:2 r:1 | Eb5:1 Bb5:3 C6:1 | D6:3 Bb5:1 r:1 | C6:2 Ab5:1 Eb5:2 | F#5:2 Ab5:1 C6:2 | Bb5:2 G5:1 D5:2 | C5:4 r:1";
    s.on(pipes).line(Organ, 0.60, 0, song);
    s.on(glass).line(Glass, 0.58, 0, song);
    s.on(breath).pad(Choir, 0.34, 3, "G3").arp(Organ, 0.38, "C2", 1.0, "0 _ _ _ _");
    s.on(plate).line(BowedMetal, 0.40, 7, "C4:5").line(BowedMetal, 0.40, 15, "G3:5");
    s.on(bells).line(TubularBell, 0.38, 3, "r:3 G4:2").line(TubularBell, 0.38, 7, "r:3 C5:2").line(TubularBell, 0.38, 11, "r:3 G4:2");
    s.on(bass).arp(Bass, 0.52, "G1", 0.5, "0 . . 0 . . 2 . 1 .");
    s.on(drops).arp(Flageolet, 0.42, "C4", 0.5, drip);
    work(&mut s);
    s.on(low).octave(-2).line(
        LowBrass,
        0.44,
        0,
        "Eb5:5 | G5:5 | Ab5:5 | G5:5 | Eb5:5 | F#5:5 | D5:5 | E5:5 | G5:5 | Bb5:5 | G5:5 | D5:5 | Eb5:5 | F#5:5 | G5:5 | Eb5:5",
    );
    s.on(choir).pad(Choir, 0.34, 3, "C4");

    // Under the floor, where the heat is.
    s.section("furnace", "Cm | % | Ab/C | % | D7b5/C | % | Gm/Bb | Cm");
    s.on(breath).pad(Choir, 0.38, 3, "G3").arp(Organ, 0.44, "C2", 1.0, "0 _ _ _ .");
    s.on(plate).line(BowedMetal, 0.48, 0, "G3:10 | r:10 | F#3:10 | G3:10");
    s.on(bells).line(TubularBell, 0.42, 0, "C5:5 | r:5 | r:5 | r:3 C5:2 | r:5 | r:5 | G4:5 | r:5");
    s.on(pipes).octave(-1).line(Organ, 0.50, 2, "r:3 C5:1 D5:1 | Eb5:4 r:1 | r:3 D5:1 Eb5:1 | F#5:4 r:1 | G5:3 D5:2 | C5:4 r:1");
    s.on(glass).line(Glass, 0.50, 2, "r:3 C5:1 D5:1 | Eb5:4 r:1 | r:3 D5:1 Eb5:1 | F#5:4 r:1 | G5:3 D5:2 | C5:4 r:1");
    s.on(bass).arp(Bass, 0.56, "G1", 0.5, "0 . . 0 . . 0 . 2 .");
    s.on(drops).arp(Marimba, 0.44, "C3", 0.5, "0 . 2 . 1 . 3 . 2 .");
    work(&mut s);
    s.on(low).line(LowBrass, 0.46, 0, "C3:5 | Eb3:5 | Ab3:5 | Eb3:5 | F#3:5 | D3:5 | G3:5 | Eb3:5");
    s.on(choir).pad(Choir, 0.34, 3, "C4");

    s.section("lens", "C | C/E | Am7 | Gsus2 | Am7/C | D | C/G | Cmaj7 | C | C/E | Am7 | G/B | Am7/C | D7b5 | Gm | Cm");
    let light = "C5:1 G5:3 F#5:1 | G5:2 E5:2 r:1 | C5:1 G5:3 A5:1 | B5:3 G5:1 r:1 | C6:2 B5:1 A5:1 G5:1 | F#5:3 D5:2 | G5:2 E5:1 D5:2 | C5:4 r:1
        | C5:1 G5:3 F#5:1 | G5:2 E5:2 r:1 | C6:1 B5:3 A5:1 | D6:3 B5:2 | C6:2 B5:1 A5:1 G5:1 | F#5:2 Ab5:1 C6:2 | Bb5:2 G5:1 D5:2 | C5:4 r:1";
    s.on(pipes).line(Organ, 0.56, 0, light);
    s.on(glass).line(Glass, 0.60, 0, light);
    s.on(breath).hairpin(0.85, 1.1).pad(Choir, 0.36, 3, "G3").arp(Organ, 0.38, "C2", 1.0, "0 _ _ _ _");
    s.on(bells).line(TubularBell, 0.38, 1, "r:3 G4:2").line(TubularBell, 0.38, 3, "r:3 D5:2").line(TubularBell, 0.38, 7, "r:3 C5:2").line(TubularBell, 0.38, 11, "r:3 D5:2");
    s.on(bass).arp(Bass, 0.50, "G1", 0.5, "0 . . 0 . . 2 . 1 .");
    s.on(drops).arp(Flageolet, 0.44, "C4", 0.5, "0 . 2 3 . 4 . 5 . 4");
    work(&mut s);
    s.on(low).octave(-1).line(
        LowBrass,
        0.42,
        0,
        "E4:5 | G4:5 | A4:5 | D4:5 | E4:5 | F#4:5 | G4:5 | E4:5 | E4:5 | G4:5 | A4:5 | G4:5 | E4:5 | F#4:5 | D4:5 | Eb4:5",
    );
    s.on(choir).pad(Choir, 0.36, 3, "C4");

    let over = "C5 | % | % | %";
    parts::edge(&mut s, over, 2, 0.65).line(Tremolo, 0.46, 0, "G5+C6:5 | F#5+C6:5 | G5+C6:5 | Ab5+C6:5").line(BowedMetal, 0.40, 0, "C5:10 | F#5:10");
    parts::heart(&mut s, 0.25, "X.x.................");
    parts::hunted(&mut s, over, 2, 0.4)
        .line(
            Spiccato,
            0.56,
            0,
            "C3:.5 C3 C3 Eb3 C3 C3 F#3 C3 Eb3 C3 | C3:.5 C3 C3 Eb3 C3 C3 G3 F#3 Eb3 D3 | C3:.5 C3 C3 Eb3 C3 C3 F#3 C3 Eb3 C3 | C3:.5 C3 C3 Ab3 C3 C3 G3 F#3 Eb3 D3",
        )
        .line(Anvil, 0.30, 0, "r:3 D4:2 | r:5 | r:3 D4:2 | r:4 D4:1");
    parts::drone(&mut s, 2, 0.6).line(LowBrass, 0.38, 0, "C2+G2:8 r:2 | C2+G2:8 r:2").line(BigFrame, 0.50, 0, "C4:1.5 C4:3.5 | r:3 C4:2 | C4:1.5 C4:3.5 | r:3 C4:2");
    parts::chase(&mut s, 2, 0.4)
        .drum(Anvil, 0.56, 0.5, "...X..X.t.|...X..X.X.")
        .drum(MidDrum, 0.52, 0.5, "x.ox.ox.xo|x.ox.ox.xx")
        .line(Brass, 0.60, 0, "r:5 | C4:1.5 C4:1.5 F#4:2 | r:5 | C4:1.5 Eb4:1.5 Db4:2");
    parts::glow(&mut s, over, 2).line(Chime, 0.42, 0, "C6:1 D6:1 G6:3 | r:5 | D6:1 G6:1 C7:3 | r:5");
    parts::voices(&mut s, 4).line(Glass, 0.42, 0, "C4+C5:10").line(Choir, 0.36, 2, "C4+C5:10");
    parts::ache(&mut s, "Cm | Ab/C | D7b5/C | Gm/Bb", 4, 0.6)
        .line(Strings, 0.36, 0, "C2+G2:5 | C2+Ab2:5 | C2+F#2:5 | Bb1+G2:5")
        .line(Duduk, 0.56, 0, "r:1 G4:1 F#4:1 G4:2 | r:1 Ab4:1 G4:1 Eb4:2 | r:1 F#4:1 Eb4:1 D4:2 | r:1 D4:1 C4:1 Bb3:2");
    s
}

fn combat() -> Piece {
    let mut s = Piece::new(Music::Combat, 290.0, 10, "Cm");
    s.loops = vec![(4, 36)];
    let motor = s.layer(Layer::new("motor", -4.0).pan(-0.2).hall(0.2));
    let bass = s.layer(Layer::new("bass", -6.5).rate(Low).hall(0.1));
    let taiko = s.layer(Layer::new("taiko", -3.5).cell(2).hall(0.2).fade(Danger, -0.4, 0.30));
    let organ = s.layer(Layer::new("organ", -8.0).rate(Low).cell(2).wide(0.6).hall(0.4).fade(Danger, -0.4, 0.3));
    let hammer = s.layer(Layer::new("hammer", -6.5).cell(2).pan(0.2).hall(0.3).fade(Danger, 0.10, 0.40).fade(Wounded, 1.3, 0.6));
    let highs = s.layer(Layer::new("highs", -10.0).rate(High).pan(-0.3).hall(0.15).fade(Danger, 0.30, 0.60).fade(Wounded, 1.2, 0.5));
    let air = s.layer(Layer::new("air", -8.0).rate(High).pan(0.15).hall(0.25).fade(Danger, 0.05, 0.40));
    let brass = s.layer(Layer::new("brass", 0.0).cell(2).pan(0.1).hall(0.35).fade(Danger, -0.2, 0.35).fade(Wounded, 1.2, 0.5).melody());
    let under = s.layer(Layer::new("under", -2.5).rate(Low).cell(2).pan(-0.15).hall(0.3).fade(Danger, 0.35, 0.65).fade(Wounded, 1.1, 0.5));
    let choir = s.layer(Layer::new("choir", -6.0).rate(Low).cell(2).wide(0.8).hall(0.5).fade(Danger, 0.60, 0.90));
    let metal = s.layer(Layer::new("metal", -7.0).cell(2).pan(0.35).hall(0.4).fade(Danger, 0.70, 0.95));

    let drive = |s: &mut Piece, vel: f32| {
        s.on(motor).arp(Spiccato, vel, "C3", 1.0, "0! 0 0 2! 0 0 1! 0 3! 2");
        s.on(bass).arp(Bass, 0.72, "G1", 1.0, "0! . . 0! . . 0 . 0 2");
        s.on(taiko).drum(Taiko, 0.90, 1.0, "X..X..X.x.|X..X..X.Xx");
        s.on(hammer).drum(Anvil, 0.66, 1.0, "......X.t.|...X....X.").drum(MidDrum, 0.56, 1.0, ".xo.xox.xx");
        s.on(highs).drum(HighDrum, 0.44, 1.0, "x.ox.oxox.").drum(Shaker, 0.34, 1.0, "xooxooxoxo");
        groove(s.on(metal), Anvil, 0.60, "D4:3 D4:3 D4:2 D4:2 | D4:3 D4:3 D4:2 C#4:1 C#4:1");
    };

    s.section("valve", "Cm | % | D7b5/C | Gm/Bb");
    drive(&mut s, 0.62);
    s.on(air).hit(Cymbal, 0.60, 0.0).swell_out(0.5);
    press(&mut s, organ, 0.64, "x _ _ x _ _ . . . .");
    s.on(under).line(LowBrass, 0.78, 0, "C3:3 C3:3 r:4 | r:10 | C3:3 D3:3 F#3:4 | G3:6 r:4");

    s.section("pressure", FORGE);
    drive(&mut s, 0.60);
    s.on(brass).line(Brass, 0.80, 0, TUNE);
    s.on(under).octave(-1).line(LowBrass, 0.80, 0, &TUNE.replace("Eb5:3 D5:3 C5:2 Bb4:2", "C5:3 C5:3 Ab4:2 Ab4:2").replace("D5:3 Bb4:5", "Bb4:3 G4:5"));
    press(&mut s, organ, 0.60, "x _ _ _ _ _ x _ x _");
    s.on(choir).pad(Choir, 0.50, 3, "G3");
    s.on(air).hit(Cymbal, 0.56, 0.0).hit(Cymbal, 0.44, 80.0).swell_out(0.5);

    // The mill alone, and what answers it.
    s.section("mill", "Cm | % | Ab7/C | % | Cm | % | D7b5 | Gm");
    drive(&mut s, 0.66);
    s.on(brass).line(
        Brass,
        0.82,
        0,
        "r:10 | r:3 G4:3 F#4:2 G4:2 | r:10 | r:3 Ab4:3 F#4:2 Eb4:2 | C5:2 r:1 C5:2 r:1 Eb5:2 C5:2 | G5:6 r:4 | F#5:3 D5:3 C5:2 Ab4:2 | Bb4:3 D5:3 G5:4",
    );
    s.on(under).line(
        LowBrass,
        0.84,
        0,
        "C3:2 r:1 C3:2 r:1 Eb3:2 F#3:2 | G3:3 r:7 | Ab3:2 r:1 Ab3:2 r:1 F#3:2 Eb3:2 | C3:3 r:7 | C3:2 r:1 C3:2 r:1 Eb3:2 F#3:2 | G3:6 r:4 | F#3:5 D3:5 | G3:6 r:4",
    );
    press(&mut s, organ, 0.66, "x . . x . . x . x .");
    s.on(choir).line(Choir, 0.54, 4, "G3+C4+Eb4:20 | F#3+C4+D4:10 | G3+Bb3+D4:10");
    s.on(air).hit(Cymbal, 0.44, 0.0).swell_out(0.6);

    s.section("flow", "Abmaj7 | Eb/G | Fm7 | Bb | Ab | Bb/F | G7sus4 | G");
    drive(&mut s, 0.60);
    s.on(brass).line(
        Brass,
        0.86,
        0,
        "C5:3 Eb5:5 D5:2 | Bb4:6 G4:4 | Ab4:3 C5:3 F5:4 | D5:7 r:3 | Eb5:3 F5:3 G5:4 | Bb5:6 Ab5:4 | G5:3 F5:3 D5:4 | B4:3 D5:3 G5:4",
    );
    s.on(under).line(LowBrass, 0.74, 0, "Ab2:10 | G2:10 | F2:10 | Bb2:6 D3:4 | Ab2:10 | F2:10 | G2:10 | G2:6 B2:4");
    press(&mut s, organ, 0.58, "x _ _ _ _ _ _ _ _ _");
    s.on(choir).hairpin(0.85, 1.1).pad(Choir, 0.54, 4, "G3");
    s.on(air).hit(Cymbal, 0.60, 0.0).swell_out(0.6);

    parts::fight::edge(&mut s, "C5 | %", 2, 0.5).line(Tremolo, 0.50, 0, "G5+C6:10 | F#5+C6:10");
    parts::fight::heart(&mut s, 1.0, "X.x.......");
    parts::fight::ache(&mut s, "Cm | % | % | %", 4, 0.6).line(Strings, 0.44, 0, "C2+G2:40").line(Duduk, 0.56, 0, "r:3 G4:3 F#4:4 | G4:3 Eb4:5 r:2 | r:3 D4:3 Eb4:4 | C4:8 r:2");
    s
}
