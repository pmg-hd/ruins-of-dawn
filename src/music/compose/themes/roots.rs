//! The city under the roots: clay flutes over streets that have been asleep for a thousand years, and something old that breathes below.
//!
//! - Explore (F sharp minor with a flat second, 7/8 as 2+2+3): a lament that steps down one house at a time, on ocarinas. Towards the light
//!   of the well it turns to D major. The voices in the streets sing the Dawn motif, one note to the bar.
//! - Temple (F sharp minor, 7/8, slow): the hall of names. People hum the same song, and the flute only answers.
//! - Combat (F sharp minor, 7/8, half as fast again): log drums, conches and shouts on the rhythm of the lament.
//! - Boss, the Jaguar of the Well: it prowls and holds its breath before every leap; the flood comes and it charges; in the dark its eyes
//!   glow, until the whole city sings its song against it.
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
    Suite::new([explore(), temple(), combat(), boss()])
}

/// Part of a quiet walk that is gone over a long drop.
fn walk(l: Layer) -> Layer {
    parts::calm(l).fade(Peril, 0.7, 0.3)
}

/// The song of the city: first half, second half.
const FIRST: &str = "C#5:2 C#5:1 B4 C#5:3 | E5:2 C#5 B4:3 | A4:2 A4:1 G4 A4:3 | B4:2 A4 F#4 r:1
    | C#5:2 C#5:1 B4 C#5:3 | E5:2 F#5 A5:3 | G5:2 F#5 E5:3 | F#5:5 r:2";
const SECOND: &str = "A5:2 A5:1 G5 F#5:3 | E5:2 C#5 E5:3 | F#5:2 F#5:1 E5 C#5:3 | B4:2 C#5 A4 r:1
    | C#5:2 E5 G5:3 | F#5:2 E5 C#5:3 | B4:2 A4 G4:3 | F#4:5 r:2";

fn explore() -> Piece {
    let mut s = Piece::new(Music::Explore, 200.0, 7, "F#m");
    s.entries = vec![0, 36];
    let bed = s.layer(parts::calm(Layer::new("bed", -9.0).rest().rate(Low).cell(2).wide(0.7).hall(0.6)).fade(Peril, 1.5, 0.2));
    let breath = s.layer(parts::calm(Layer::new("breath", -12.0).rest().rate(Low).cell(2).hall(0.5)));
    let solo = s.layer(walk(Layer::new("solo", -1.0).rate(Low).cell(4).pan(-0.08).hall(0.6)).fade(Motion, 0.50, 0.20).melody());
    let clay = s.layer(walk(Layer::new("clay", 0.0).rate(Low).cell(4).pan(-0.12).hall(0.45)).fade(Motion, 0.20, 0.50).pass(0, 2).melody());
    let low = s.layer(walk(Layer::new("low reed", 0.0).rate(Low).cell(4).pan(-0.1).hall(0.45)).fade(Motion, 0.20, 0.50).pass(1, 2).melody());
    let high = s.layer(walk(Layer::new("high", 0.0).rate(Low).cell(4).pan(0.05).hall(0.5)).fade(Motion, 0.20, 0.50).melody());
    let sister = s.layer(walk(Layer::new("sister", -5.0).rate(Low).cell(4).pan(0.3).hall(0.5)).fade(Motion, 0.30, 0.60));
    let far = s.layer(walk(Layer::new("far", -8.0).rate(Low).cell(4).pan(0.5).hall(0.85)));
    let choir = s.layer(walk(Layer::new("choir", -6.0).rate(Low).cell(2).wide(0.7).hall(0.6)).fade(Motion, 0.15, 0.50));
    let harp = s.layer(walk(Layer::new("harp", -7.0).pan(-0.4).hall(0.4)).fade(Motion, 0.10, 0.45));
    let logs = s.layer(walk(Layer::new("logs", -7.0).rate(Low).pan(0.25).hall(0.3)).fade(Motion, 0.25, 0.60));
    let bass = s.layer(walk(Layer::new("bass", -7.0).rate(Low).cell(2).hall(0.15)).fade(Motion, 0.15, 0.50));
    let skins = s.layer(walk(Layer::new("skins", -7.0).rate(Low).hall(0.35)).fade(Motion, 0.35, 0.70));
    let seeds = s.layer(walk(Layer::new("seeds", -15.0).pan(0.35).hall(0.2)).fade(Motion, 0.45, 0.80));
    let run = s.layer(walk(Layer::new("run", -9.0).pan(-0.25).hall(0.25)).fade(Motion, 0.70, 1.0));

    // The broken stair: one flute below, and somebody answers from a street nobody can see.
    s.section("stair", "F#m | % | G6/F# | % | F#m | % | D | Em7");
    s.on(bed).pad(Pad, 0.42, 3, "F#3");
    s.on(breath).line(BigFrame, 0.44, 0, "C4:7 | r:4 C4:3 | C4:7 | r:7 | C4:7 | r:4 C4:3 | C4:7 | r:7");
    s.on(solo).line(Ocarina, 0.50, 0, "C#5:2 C#5:1 B4 C#5:3 | C#5:5 r:2 | r:7 | r:7 | C#5:2 C#5:1 B4 C#5:3 | F#5:5 r:2 | r:7 | r:7");
    s.on(high).line(Ocarina, 0.52, 0, "C#5:2 C#5:1 B4 C#5:3 | C#5:5 r:2 | r:7 | r:7 | C#5:2 C#5:1 B4 C#5:3 | F#5:5 r:2 | r:7 | r:7");
    s.on(far).line(Ocarina, 0.46, 2, "B4:2 B4:1 A4 B4:3 | B4:5 r:2 | r:7 | r:7 | F#5:2 E5 D5:3 | E5:5 r:2");
    s.on(harp).arp(Harp, 0.40, "F#2", 1.0, "0 . . . 3 . 2");
    s.on(bass).line(Bass, 0.42, 0, "F#2:14 | F#2:14 | F#2:14 | D2:7 | E2:7");
    s.on(logs).line(SlitDrum, 0.44, 0, "F#2:1 r:3 C#3:1 r F#2:1 | r:4 C#3:1 r:2 | F#2:1 r:3 B2:1 r F#2:1 | r:4 B2:1 r:2 | F#2:1 r:3 C#3:1 r F#2:1 | r:4 C#3:1 r:2 | D3:1 r:3 A2:1 r D3:1 | E3:1 r:3 B2:1 r E3:1");

    let verse = "F#m | Aadd9 | D | Bm7 | F#m | A | G6 | F#m | D | A | F#m | Bm7 | A7/C# | F#m | G6 | F#m";
    let ground = "F#2:4 C#3:3 | A2:4 E2:3 | D2:4 A2:3 | B2:4 F#2:3 | F#2:4 C#3:3 | A2:4 C#3:3 | G2:4 B2:3 | F#2:4 C#2+C#3:3
        | D3:4 A2:3 | A2:4 E2:3 | F#2:4 C#3:3 | B2:4 F#2:3 | C#3:4 A2:3 | F#2:4 C#3:3 | G2:4 D2+D3:3 | F#2:4 F#2:3";
    let steps = "F#2:1 r C#3 r F#2 A2 C#3 | F#2:1 r C#3 r A2 C#3 A2";
    s.section("song", verse);
    s.on(bed).pad(Pad, 0.38, 3, "F#3");
    s.on(breath).line(BigFrame, 0.40, 0, "C4:7 | r:7 | C4:7 | r:7 | C4:7 | r:7 | C4:7 | r:4 C4:3 | C4:7 | r:7 | C4:7 | r:7 | C4:7 | r:7 | C4:7 | r:4 C4:3");
    s.on(solo).line(Ocarina, 0.56, 0, FIRST).line(Ocarina, 0.56, 8, SECOND);
    s.on(clay).line(Ocarina, 0.66, 0, FIRST).line(Ocarina, 0.66, 8, SECOND);
    s.on(low).octave(-1).line(Chalumeau, 0.62, 0, FIRST).line(Chalumeau, 0.62, 8, SECOND);
    s.on(sister).line(
        Ocarina,
        0.48,
        8,
        "F#5:2 F#5:1 E5 D5:3 | C#5:2 A4 C#5:3 | C#5:2 C#5:1 B4 A4:3 | F#4:2 A4 F#4 r:1 | A4:2 C#5 E5:3 | C#5:2 B4 A4:3 | G4:2 F#4 D4:3 | F#4:5 r:2",
    );
    s.on(far).line(Ocarina, 0.44, 3, "r:4 F#5:1 E5 C#5 | r:7 | r:7 | r:7 | r:4 C#6:2 A5:1");
    s.on(harp).arp(Harp, 0.46, "F#2", 1.0, "0 . 3 . 4 . 3 | 0 . 3 . 5 4 3");
    s.on(bass).line(Bass, 0.50, 0, ground);
    s.on(logs).line(SlitDrum, 0.50, 0, &[steps; 8].join(" | "));
    s.on(skins).line(BigFrame, 0.50, 0, &["C4:2 C#4 C4:1 C#4:2 | C4:2 C#4 C#4:1 C4 C#4"; 8].join(" | "));
    s.on(seeds).drum(SeedRattle, 0.42, 1.0, "x.x.x.o");
    s.on(run).drum(MidDrum, 0.44, 0.5, "x...o...x.o.o.|x...o...x.x.oo");

    // The streets. Nobody sings a tune: the houses drum to each other and the voices only breathe.
    s.section("streets", "F#m | G6 | Aadd9 | F#m | D | G6 | F#m | % | Bm7 | G6 | D | Em7");
    s.on(breath).line(BigFrame, 0.44, 0, "C4:4 C4:3 | r:7 | C4:4 C4:3 | r:7 | C4:4 C4:3 | r:7 | C4:4 C4:3 | r:7 | C4:4 C4:3 | r:7 | C4:4 C4:3 | r:7");
    s.on(choir).line(
        Choir,
        0.48,
        0,
        "A3+F#4:7 | B3+G4:7 | C#4+A4:7 | F#4+C#5:7 | D4+A4:7 | B3+G4:7 | A3+F#4:13 r:1 | D4+F#4:7 | D4+G4:7 | D4+A4:7 | B3+G4:6 r:1",
    );
    s.on(solo).line(Harp, 0.50, 0, "F#3:2 C#4 A4:3 | G3:2 D4 B4:3 | A3:2 E4 C#5:3 | F#3:2 C#4 A4:3 | D3:2 A3 F#4:3 | G3:2 D4 B4:3 | F#3:2 C#4 A4:3 | r:7 | B2:2 F#3 D4:3 | G3:2 D4 B4:3 | D3:2 A3 F#4:3 | E3:2 B3 G4:3");
    s.on(harp).arp(Harp, 0.50, "F#2", 0.5, "0! . 3 . 2 . 4 . 3 . 5 4 3 2");
    s.on(far).line(Ocarina, 0.44, 3, "r:4 C#5:1 E5 F#5 | r:7 | r:7 | F#5:2 E5:1 C#5:4 | r:7 | r:7 | r:7 | r:4 B4:1 D5 E5");
    s.on(bass).line(
        Bass,
        0.52,
        0,
        "F#2:2 F#2 C#3:3 | G2:2 G2 D3:3 | A2:2 A2 E2:3 | F#2:2 F#2 C#3:3 | D2:2 D2 A2:3 | G2:2 G2 B2:3 | F#2:2 F#2 C#3:3 | F#2:2 E2 C#3:3 | B2:2 B2 F#2:3 | G2:2 G2 D3:3 | D2:2 D2 A2:3 | E2:2 E2 B2:3",
    );
    s.on(logs).line(SlitDrum, 0.56, 0, &["F#2:1 C#3 F#2 A2 C#3 F#2 A2 | F#2:1 C#3 A2 C#3 F#2 C#3:.5 C#3 A2:1"; 6].join(" | "));
    s.on(skins).line(BigFrame, 0.54, 0, &["C4:2 C#4 C4:1 C#4 C#4 | C4:2 C#4:1 C4 C4 C#4 C#4"; 6].join(" | "));
    s.on(seeds).drum(SeedRattle, 0.46, 0.5, "x.o.x.o.x.o.oo");
    s.on(run).drum(MidDrum, 0.46, 0.5, "x..xo.x.x..xoo").drum(Rim, 0.36, 0.5, "..o...o.o...o.");

    // Daylight falls down the well.
    let day = "F#5:2 F#5:1 G5 A5:3 | D6:2 A5 A5 r:1 | E5:2 E5:1 F#5 A5:3 | C#6:5 r:2 | D6:2 C#6 B5:3 | A5:2 B5:1 A5 F#5:3 | G5:2 G5:1 A5 B5:3 | A5:5 r:2
        | F#5:2 F#5:1 G5 A5:3 | C#6:2 A5 F#5:3 | D6:2 B5 G5:3 | A5:2 F#5 D5 r:1 | E5:2 E5:1 F#5 G5:3 | B5:2 A5 G5:3 | G5:2 E5 D5:3 | C#5:5 r:2";
    s.section("well", "D | % | A | % | Bm7 | D | G6 | A | D | F#m | G6 | D | Em7 | % | G6 | F#m");
    s.on(bed).hairpin(0.9, 1.2).pad(Pad, 0.40, 4, "F#3");
    s.on(breath).line(BigFrame, 0.38, 0, "C4:7 | r:7 | C4:7 | r:7 | C4:7 | r:7 | C4:7 | r:7 | C4:7 | r:7 | C4:7 | r:7 | C4:7 | r:7 | C4:7 | r:4 C4:3");
    s.on(solo).line(Ocarina, 0.54, 0, day);
    s.on(high).hairpin(0.85, 1.0).line(Ocarina, 0.68, 0, day);
    s.on(sister).line(
        Ocarina,
        0.52,
        0,
        "D5:2 D5:1 E5 F#5:3 | A5:2 F#5 F#5 r:1 | C#5:2 C#5:1 D5 E5:3 | A5:5 r:2 | B5:2 A5 D5:3 | F#5:2 G5:1 F#5 D5:3 | D5:2 D5:1 F#5 G5:3 | E5:5 r:2
        | D5:2 D5:1 E5 F#5:3 | A5:2 F#5 C#5:3 | B5:2 G5 D5:3 | F#5:2 D5 A4 r:1 | B4:2 B4:1 D5 E5:3 | G5:2 E5 B4:3 | D5:2 B4 B4:3 | A4:5 r:2",
    );
    s.on(choir).line(Choir, 0.40, 0, "F#3+D4:14 | E3+C#4:14 | F#3+D4:14 | G3+D4:7 | E3+C#4:7 | F#3+D4:7 | F#3+C#4:7 | G3+D4:7 | F#3+D4:7 | G3+B3:14 | G3+D4:7 | F#3+C#4:6 r:1");
    s.on(harp).arp(Harp, 0.50, "D2", 0.5, "0 2 3 4 5 4 6 5 4 3 5 4 3 2");
    s.on(bass).line(
        Bass,
        0.50,
        0,
        "D2:4 A2:3 | D2:4 F#2:3 | A2:4 E2:3 | A2:4 C#3:3 | B2:4 F#2:3 | D2:4 A2:3 | G2:4 D3:3 | A2:4 E2:3 | D2:4 A2:3 | F#2:4 C#3:3 | G2:4 B2:3 | D3:4 A2:3 | E2:4 B2:3 | E2:4 G2:3 | G2:4 D3:3 | F#2:4 C#3:3",
    );
    s.on(logs).line(SlitDrum, 0.46, 0, &["D3:1 r A2 r D3 r A2 | D3:1 r A2 A2 D3 r A2"; 8].join(" | "));
    s.on(skins).line(BigFrame, 0.46, 0, &["C4:4 C#4:2 C#4:1 | C4:2 C#4 C4 C#4:1"; 8].join(" | "));
    s.on(seeds).drum(SeedRattle, 0.42, 1.0, "x.x.x.o");
    s.on(run).drum(MidDrum, 0.42, 0.5, "x.....o.x...o.|x.....o.x.o.o.");

    // The song again, from deeper down: the reed has it, and the flutes throw leaves on it.
    s.section("below", "F#m | Aadd9 | D | Bm7 | D | A | Em7 | F#m | Bm7 | A | D | Bm7 | A7/C# | F#m | G6 | F#m");
    s.on(bed).pad(Pad, 0.36, 3, "F#3");
    s.on(breath).line(BigFrame, 0.44, 0, "C4:7 | r:7 | C4:7 | r:4 C4:3 | C4:7 | r:7 | C4:7 | r:4 C4:3 | C4:7 | r:7 | C4:7 | r:4 C4:3 | C4:7 | r:7 | C4:7 | r:4 C4:3");
    s.on(solo).octave(-1).line(Chalumeau, 0.54, 0, FIRST).line(Chalumeau, 0.54, 8, SECOND);
    s.on(clay).octave(-1).line(Chalumeau, 0.64, 0, FIRST).line(Chalumeau, 0.64, 8, SECOND);
    s.on(low).line(
        Ocarina,
        0.66,
        0,
        "C#5:1 D5 C#5 B4 C#5:3 | E5:1 F#5 E5 C#5 B4:3 | A4:1 B4 A4 G4 A4:3 | B4:2 A4:1 G4 F#4:2 r:1 | C#5:1 D5 C#5 B4 C#5:3 | E5:1 E5 F#5:2 A5:3 | G5:1 A5 G5 F#5 E5:3 | F#5:5 r:2
        | A5:1 B5 A5 G5 F#5:3 | E5:2 C#5 E5:3 | F#5:1 G5 F#5 E5 C#5:3 | B4:2 C#5 A4 r:1 | C#5:1 D5 E5:2 G5:3 | F#5:1 G5 F#5 E5 C#5:3 | B4:2 A4 G4:3 | F#4:5 r:2",
    );
    s.on(far).line(Ocarina, 0.46, 0, "r:7 | r:5 C#5:1 E5 | F#5:5 r:2 | r:4 D5:1 E5 F#5 | r:7 | r:7 | r:4 G5:1 F#5 E5 | C#5:5 r:2 | r:7 | r:4 C#5:1 E5 A5 | F#5:5 r:2 | r:7 | r:7 | r:4 A5:1 G5 F#5 | D5:5 r:2");
    s.on(choir).line(Choir, 0.38, 8, "F#3+D4:7 | E3+C#4:7 | F#3+D4:7 | F#3+B3:7 | G3+C#4:7 | F#3+C#4:7 | G3+D4:7 | F#3+C#4:6 r:1");
    s.on(harp).arp(Harp, 0.44, "F#2", 1.0, "0 . 3 . 4 . 3 | 0 . 3 . 5 4 3");
    s.on(bass).line(
        Bass,
        0.50,
        0,
        "F#2:4 C#3:3 | A2:4 E2:3 | D2:4 A2:3 | B2:4 F#2:3 | D2:4 F#2:3 | A2:4 C#3:3 | E2:4 G2:3 | F#2:4 C#3:3 | B2:4 F#2:3 | A2:4 E2:3 | D2:4 A2:3 | B2:4 F#2:3 | C#3:4 A2:3 | F#2:4 C#3:3 | G2:4 D2+D3:3 | F#2:4 F#2:3",
    );
    s.on(logs).line(SlitDrum, 0.50, 0, &[steps; 8].join(" | "));
    s.on(skins).line(BigFrame, 0.50, 0, &["C4:2 C#4 C4:1 C#4:2 | C4:2 C#4 C#4:1 C4 C#4"; 8].join(" | "));
    s.on(seeds).drum(SeedRattle, 0.42, 1.0, "x.x.x.o");
    s.on(run).drum(MidDrum, 0.44, 0.5, "x...o...x.o.o.|x...o...x.x.oo");

    // Stone. A drum that might be a paw, and the last flute is only an echo.
    s.section("stone", "F#m | % | % | G6/F# | F#m | % | % | G6/F# | F#m | % | G6/F# | %");
    s.on(bed).line(Pad, 0.40, 0, "F#3+A3+C#4:14 | r:14 | F#3+A3+C#4:14 | r:14 | F#3+A3+C#4:14 | G3+B3+D4:14");
    s.on(breath).line(BigFrame, 0.50, 0, "C4:4 C4:3 | r:7 | r:7 | r:7 | C4:4 C4:3 | r:7 | r:7 | r:7 | C4:4 C4:3 | r:7 | r:7 | r:7");
    s.on(far).line(Ocarina, 0.50, 1, "C#5:2 C#5:1 B4 C#5:3 | A4:5 r:2 | r:7 | r:7 | F#5:2 F#5:1 E5 F#5:3 | C#5:5 r:2 | r:7 | r:7 | r:4 B4:1 A4 G4 | r:7");
    s.on(logs).line(SlitDrum, 0.44, 0, "r:7 | r:7 | F#2:1 r F#2 r G2 A2 F#2 | r:7 | r:7 | r:7 | F#2:1 r F#2 r G2 A2 F#2 | r:7 | r:7 | r:7 | F#2:1 r F#2 r G2 A2 F#2 | r:7");
    s.on(harp).arp(Harp, 0.36, "F#2", 1.0, "0 . . . 3 . 2");
    s.on(bass).line(Bass, 0.42, 0, "F#2:14 | F#2:14 | F#2:14 | F#2:14 | F#2:14 | F#2:14");

    moods(&mut s, 0.35);
    s
}

/// What the city adds when something happens, over a pedal on F sharp.
fn moods(s: &mut Piece, hall: f32) {
    // Two whistles that cannot agree, and dry seeds.
    parts::edge(s, "F#5 | % | % | %", 4, 0.5)
        .line(Ocarina, 0.44, 0, "F#5:7 | F#5:7 | F#5:7 | E5:7")
        .line(Tremolo, 0.44, 0, "C#6+F#6:14 | B5+F#6:14")
        .line(SeedRattle, 0.44, 0, "D4:4 D4:3 | r:4 D4:3 | D4:4 D4:3 | r:4 D4:3");
    parts::heart(s, 1.0, "X.x...........");

    // It goes where she goes.
    parts::hunted(s, "F#m | %", 1, hall)
        .line(SlitDrum, 0.64, 0, "F#2:1 F#2 A2 F#2 G2 F#2 C#3 | F#2:1 F#2 A2 F#2 C#3 A2 G2")
        .line(Pizzicato, 0.46, 0, "F#2:4 G2:3 | F#2:4 A2:3");
    parts::drone(s, 2, 0.4).line(Chalumeau, 0.50, 0, "F#2+C#3:13 r:1").line(BigFrame, 0.42, 0, "D4:7 | r:4 C4:3");
    parts::chase(s, 2, hall)
        .drum(MidDrum, 0.54, 0.5, "x.x.o.x.x.oox.|x.xoo.x.x.xxxx")
        .drum(Taiko, 0.58, 1.0, "X...x..|X...x.x")
        .drum(HighDrum, 0.36, 0.5, "..o...o...o.oo")
        .line(Horn, 0.60, 0, "F#3+C#4:4 r:3 | G3+D4:4 F#3+C#4:3");

    parts::glow(s, "F#5 | % | % | %", 4)
        .line(Flageolet, 0.50, 0, "F#5:2 B5 C#6:3 | F#6:2 C#6 B5:3 | F#5:2 B5 E6:3 | F#6:2 E6 C#6:3")
        .line(Harp, 0.36, 0, "r:1 F#4:2 B4 C#5:2 | r:1 F#5:2 C#5 B4:2 | r:1 F#4:2 B4 E5:2 | r:1 F#5:2 E5 C#5:2");
    parts::voices(s, 2).line(Choir, 0.38, 0, "E3+B3+E4:14 | A3+E4+B4:14");

    parts::ache(s, "F#m | % | D | % | Bm7 | % | G6 | %", 4, 0.55)
        .pad(Pad, 0.42, 3, "C#3")
        .line(Chalumeau, 0.60, 0, "C#4:2 C#4:1 B3 C#4:3 | r:7 | A3:2 A3:1 G3 A3:3 | r:7 | D4:2 D4:1 C#4 B3:3 | r:7 | B3:2 A3 G3:3 | r:7");
}

fn temple() -> Piece {
    let mut s = Piece::new(Music::Temple, 126.0, 7, "F#m");
    let bed = s.layer(parts::calm(Layer::new("bed", -9.0).rest().rate(Low).cell(2).wide(0.7).hall(0.7)).fade(Peril, 1.5, 0.2));
    let drops = s.layer(walk(Layer::new("drops", -8.0).rest().rate(Low).cell(4).pan(0.35).hall(0.85)));
    let names = s.layer(walk(Layer::new("names", 0.0).rate(Low).cell(4).wide(0.5).hall(0.6)).pass(0, 2).melody());
    let clay = s.layer(walk(Layer::new("clay", 0.0).rate(Low).cell(4).pan(0.1).hall(0.7)).pass(1, 2).melody());
    let hands = s.layer(walk(Layer::new("hands", -2.0).rate(Low).cell(4).pan(-0.25).hall(0.7)).melody());
    let hum = s.layer(walk(Layer::new("hum", -6.0).rate(Low).cell(2).wide(0.8).hall(0.65)).fade(Motion, 0.15, 0.50));
    let harp = s.layer(walk(Layer::new("harp", -8.0).pan(-0.4).hall(0.55)).fade(Motion, 0.25, 0.60));
    let bass = s.layer(walk(Layer::new("bass", -8.0).rate(Low).cell(2).hall(0.35)).fade(Motion, 0.15, 0.50));
    let logs = s.layer(walk(Layer::new("logs", -9.0).rate(Low).pan(0.25).hall(0.55)).fade(Motion, 0.45, 0.80));
    let skins = s.layer(walk(Layer::new("skins", -8.0).rate(Low).cell(2).hall(0.5)).fade(Motion, 0.60, 0.95));

    s.section("gate", "F#m | % | G6/F# | %");
    s.on(bed).pad(Pad, 0.42, 3, "F#3");
    s.on(drops).line(Flageolet, 0.46, 0, "r:2 C#6:5 | r:6 F#6:1 | r:2 B5:5 | r:7");
    s.on(hands).line(Flageolet, 0.50, 1, "F#5:2 A5 C#6:3 | r:7 | r:7");
    s.on(bass).line(Bass, 0.42, 0, "F#2:14 | F#2:14");
    s.on(harp).arp(Harp, 0.34, "F#3", 1.0, "0 . . . 2 . .");
    s.on(logs).line(SlitDrum, 0.40, 0, "F#2:.5 r:3.5 C#3:.5 r:2.5 | r:7 | F#2:.5 r:3.5 B2:.5 r:2.5 | r:7");

    s.section("names", "F#m | Aadd9 | D | Bm7 | F#m | A | G6 | F#m");
    s.on(bed).pad(Pad, 0.34, 3, "F#3");
    s.on(names).octave(-1).line(Choir, 0.66, 0, FIRST);
    s.on(clay).line(Ocarina, 0.54, 0, FIRST);
    s.on(drops).line(Flageolet, 0.38, 0, "r:7 | r:5 E6:2 | r:7 | r:5 D6:2 | r:7 | r:7 | r:5 B5:2 | r:3 C#6:4");
    s.on(hum).line(Choir, 0.40, 0, "F#3:7 | E3:7 | D3:7 | D3:7 | F#3:7 | E3+C#4:7 | D3+B3:7 | C#3+A3:6 r:1");
    s.on(harp).arp(Harp, 0.40, "F#2", 1.0, "0 . 2 . 3 . 4");
    s.on(bass).line(Bass, 0.46, 0, "F#2:7 | A2:7 | D2:7 | B2:7 | F#2:7 | A2:4 C#3:3 | G2:7 | F#2:7");
    s.on(logs).line(SlitDrum, 0.44, 0, &["F#2:.5 r:1.5 C#3:.5 r:1.5 F#2:.5 r:2.5 | F#2:.5 r:1.5 C#3:.5 r:1.5 A2:.5 r:.5 C#3:.5 r:1.5"; 4].join(" | "));
    s.on(skins).line(BigFrame, 0.46, 0, &["C4:4 C#4:3 | C4:4 C4:2 C#4:1"; 4].join(" | "));

    // Three stone hands, three notes, each of them turned another way.
    s.section("hands", "Bm7 | F#m | G6 | D | Em7 | Bm7 | A | %");
    s.on(bed).pad(Pad, 0.38, 3, "F#3");
    s.on(hands).line(Flageolet, 0.54, 0, "F#5:2 A5 D6:3 | C#6:5 r:2 | D6:2 B5 G5:3 | F#5:5 r:2 | G5:2 B5 E6:3 | D6:5 r:2 | E6:2 C#6 A5:3 | E5:5 r:2");
    s.on(drops).line(Flageolet, 0.34, 1, "r:5 A5:2 | r:7 | r:5 D6:2 | r:7 | r:5 B5:2 | r:7 | r:5 C#6:2");
    s.on(hum).line(Choir, 0.42, 0, "F#3+B3:7 | F#3+C#4:7 | G3+D4:7 | F#3+D4:7 | G3+B3:7 | F#3+B3:7 | E3+C#4:13 r:1");
    s.on(harp).arp(Harp, 0.40, "B1", 1.0, "0 . 2 . 4 . 3");
    s.on(bass).line(Bass, 0.46, 0, "B2:7 | F#2:7 | G2:7 | D2:7 | E2:7 | B2:7 | A2:7 | A2:4 E2:3");
    s.on(logs).line(SlitDrum, 0.44, 0, &["F#2:.5 r:1.5 B2:.5 r:1.5 F#2:.5 r:2.5 | F#2:.5 r:1.5 B2:.5 r:1.5 C#3:.5 r:.5 B2:.5 r:1.5"; 4].join(" | "));
    s.on(skins).line(BigFrame, 0.44, 0, &["C4:7 | C4:4 C4:2 C#4:1"; 4].join(" | "));

    s.section("answer", "D | A | F#m | Bm7 | A7/C# | F#m | G6 | F#m");
    s.on(bed).hairpin(0.9, 1.1).pad(Pad, 0.36, 4, "F#3");
    s.on(names).octave(-1).line(Choir, 0.70, 0, SECOND);
    s.on(clay).line(Ocarina, 0.56, 0, SECOND);
    s.on(hands).line(Flageolet, 0.40, 1, "r:5 C#6:1 E6 | r:7 | r:5 D6:1 F#6 | r:7 | r:5 C#6:1 F#6 | r:7 | r:2 A5 C#6:3");
    s.on(hum).line(Choir, 0.42, 0, "D3+A3:7 | E3+A3:7 | C#3+A3:7 | D3+F#3:7 | E3+A3:7 | C#3+A3:7 | D3+G3:7 | C#3+F#3:6 r:1");
    s.on(harp).arp(Harp, 0.42, "F#2", 1.0, "0 . 2 . 3 . 4");
    s.on(bass).line(Bass, 0.48, 0, "D2:7 | A2:7 | F#2:7 | B2:4 A2:3 | C#3:7 | F#2:7 | G2:4 D2:3 | F#2:7");
    s.on(logs).line(SlitDrum, 0.46, 0, &["F#2:.5 r:1.5 C#3:.5 r:1.5 F#2:.5 r:2.5 | F#2:.5 r:1.5 C#3:.5 r:1.5 A2:.5 r:.5 C#3:.5 r:1.5"; 4].join(" | "));
    s.on(skins).line(BigFrame, 0.48, 0, &["C4:4 C#4:3 | C4:4 C4:2 C#4:1"; 4].join(" | "));

    // Rain on the archive.
    s.section("rain", "F#m | % | G6/F# | % | F#m | % | G6/F# | %");
    s.on(bed).hairpin(1.0, 0.75).pad(Pad, 0.42, 3, "F#3");
    s.on(drops).line(Flageolet, 0.46, 0, "r:3 C#6:4 | r:6 A5:1 | r:3 B5:4 | r:7 | r:1 F#6:6 | r:5 C#6:2 | r:3 D6:4 | r:7");
    s.on(hands).line(Ocarina, 0.40, 3, "r:4 C#5:3 | C#5:2 B4:1 A4 C#5:3 | A4:5 r:2 | r:7 | r:7");
    s.on(hum).line(Choir, 0.36, 0, "C#3+F#3:14 | D3+G3:14 | C#3+F#3:14 | D3+G3:13 r:1");
    s.on(bass).line(Bass, 0.42, 0, "F#2:14 | F#2:14 | F#2:14 | F#2:14");
    s.on(harp).arp(Harp, 0.34, "F#3", 1.0, "0 . . . 2 . .");
    s.on(logs).line(SlitDrum, 0.40, 0, "F#2:.5 r:3.5 C#3:.5 r:2.5 | r:7 | F#2:.5 r:3.5 B2:.5 r:2.5 | r:7 | F#2:.5 r:3.5 C#3:.5 r:2.5 | r:7 | F#2:.5 r:3.5 B2:.5 r:2.5 | r:7");

    moods(&mut s, 0.5);
    s
}

/// Log drums of the fights; the boss begins with half of them.
const LOGS: &str = "F#2:1 C#3:.5 F#2 A2:1 C#3 F#2 B2:.5 A2 C#3:1 | F#2:1 C#3:.5 F#2 A2:1 F#2 C#3 A2:.5 G2 F#2:1";

fn combat() -> Piece {
    let mut s = Piece::new(Music::Combat, 300.0, 7, "F#m");
    s.loops = vec![(4, 44)];
    let logs = s.layer(Layer::new("logs", -3.0).cell(2).pan(-0.2).hall(0.2));
    let bass = s.layer(Layer::new("bass", -6.0).rate(Low).hall(0.1));
    let deep = s.layer(Layer::new("deep", -3.0).cell(2).hall(0.22).fade(Danger, -0.4, 0.30));
    let mids = s.layer(Layer::new("mids", -4.5).cell(2).hall(0.22).pan(0.2).fade(Danger, 0.10, 0.40).fade(Wounded, 1.3, 0.6));
    let seeds = s.layer(Layer::new("seeds", -12.0).pan(0.35).hall(0.15).fade(Danger, 0.05, 0.35));
    let highs = s.layer(Layer::new("highs", -9.0).pan(-0.3).hall(0.2).fade(Danger, 0.35, 0.65).fade(Wounded, 1.2, 0.5));
    let air = s.layer(Layer::new("air", -9.0).rate(High).pan(0.15).hall(0.25).fade(Danger, 0.05, 0.40));
    let conch = s.layer(Layer::new("conch", 0.0).cell(2).pan(0.1).hall(0.35).fade(Danger, -0.2, 0.35).fade(Wounded, 1.2, 0.5).melody());
    let clay = s.layer(Layer::new("clay", -3.0).cell(2).pan(-0.25).hall(0.4).fade(Danger, 0.35, 0.65).fade(Wounded, 1.1, 0.5));
    let chant = s.layer(Layer::new("chant", -4.0).rate(Low).cell(2).wide(0.7).hall(0.4).fade(Danger, 0.55, 0.85));
    let chords = s.layer(Layer::new("chords", -8.0).rate(Low).wide(0.8).hall(0.4).fade(Danger, -0.4, 0.3));
    let stabs = s.layer(Layer::new("stabs", -4.0).pan(0.1).hall(0.3).fade(Danger, 0.70, 0.95));

    let band = |s: &mut Piece, bars: usize| {
        s.on(logs).line(SlitDrum, 0.80, 0, &vec![LOGS; bars / 2].join(" | "));
        s.on(deep).drum(Taiko, 0.92, 0.5, "X...X...x.x...|X...X..xx.x.x.").drum(BigFrame, 0.60, 1.0, "..t.t.t");
        s.on(mids).drum(MidDrum, 0.60, 0.5, "..x.x.x.x..xo.|..x.x.x.x.xxxx");
        s.on(seeds).drum(SeedRattle, 0.50, 0.5, "x.o.x.o.x.o.oo");
        s.on(highs).drum(HighDrum, 0.42, 0.5, "x.oxo.x.oxo.xo");
    };

    s.section("gather", "F#m | % | G | F#m");
    band(&mut s, 4);
    s.on(bass).line(Bass, 0.70, 0, "F#2:2 F#2 F#2:3 | F#2:2 F#2 A2:3 | G2:2 G2 G2:3 | F#2:2 F#2 C#3:3");
    s.on(air).hit(Cymbal, 0.60, 0.0);
    s.on(chords).pad(Strings, 0.38, 3, "A3");
    s.on(stabs).line(Brass, 0.70, 0, "F#2+C#3+F#3:1 r:6 | r:7 | G2+D3+G3:1 r:6 | F#2+C#3+F#3:1 r:6");

    let call = "F#4:2 F#4:1 G4 A4:3 | C#5:2 A4 F#4:3 | G4:2 G4:1 A4 B4:3 | A4:2 G4 F#4:3
        | F#4:2 F#4:1 G4 A4:3 | C#5:2 E5 C#5:3 | D5:2 C#5 A4:3 | B4:5 r:2
        | D5:2 D5:1 C#5 B4:3 | C#5:2 A4 F#4:3 | B4:2 B4:1 A4 G4:3 | A4:2 B4 D5:3
        | D5:2 E5:1 D5 B4:3 | E5:2 C#5 A4:3 | B4:2 A4 G4:3 | F#4:5 r:2";
    let low = "F#2:2 F#2 F#2:3 | F#2:2 F#2 A2:3 | G2:2 G2 D3:3 | F#2:2 F#2 C#3:3 | F#2:2 F#2 F#2:3 | A2:2 A2 C#3:3 | D3:2 D3 A2:3 | E2:2 E2 G2:3
        | B2:2 B2 F#2:3 | F#2:2 F#2 A2:3 | G2:2 G2 B2:3 | D3:2 D3 A2:3 | G2:2 G2 D3:3 | A2:2 A2 E2:3 | G2:2 G2 B2:3 | F#2:2 F#2 C#3:3";
    s.section("conches", "F#m | % | G | F#m | % | A | D | Em7 | Bm | F#m | G | D | G6 | A | G | F#m");
    band(&mut s, 16);
    s.on(bass).line(Bass, 0.72, 0, low);
    s.on(conch).line(Horn, 0.92, 0, call);
    s.on(clay).octave(1).line(Ocarina, 0.86, 0, call);
    s.on(chords).pad(Strings, 0.38, 3, "A3");
    s.on(chant).line(
        Choir,
        0.74,
        0,
        "r:4 F#3+C#4:3 | r:7 | r:4 G3+D4:3 | r:4 F#3+C#4:3 | r:4 F#3+C#4:3 | r:7 | r:4 F#3+D4:3 | E3+B3:5 r:2
        | r:4 F#3+D4:3 | r:7 | r:4 G3+D4:3 | r:4 F#3+D4:3 | r:4 G3+D4:3 | r:4 E3+C#4:3 | G3+D4:7 | F#3+C#4:5 r:2",
    );
    s.on(stabs).line(
        Brass,
        0.72,
        0,
        "F#2+C#3+A3:1 r:6 | r:4 F#2+C#3+A3:1 r:2 | G2+D3+B3:1 r:6 | r:4 F#2+C#3+A3:1 r:2 | F#2+C#3+A3:1 r:6 | r:4 A2+E3+C#4:1 r:2 | D3+A3+F#4:1 r:6 | E3+B3+G4:3 r:4
        | B2+F#3+D4:1 r:6 | r:4 F#2+C#3+A3:1 r:2 | G2+D3+B3:1 r:6 | r:4 D3+A3+F#4:1 r:2 | G2+D3+B3:1 r:6 | r:4 A2+E3+C#4:1 r:2 | G2+D3+B3:4 r:3 | F#2+C#3+A3:4 r:3",
    );

    // Skins and shouts: one street calls, the other answers.
    s.section("streets", "F#m | % | G | F#m | Bm | % | C | Bm");
    s.on(air).hit(Cymbal, 0.46, 0.0).swell_out(0.60);
    s.on(logs).line(SlitDrum, 0.84, 0, &["F#2:.5 F#2 C#3:1 F#2:.5 F#2 A2:1 F#2:.5 F#2 C#3:1 B2 | F#2:.5 F#2 C#3:1 F#2:.5 F#2 B2:1 A2:.5 A2 G2:1 F#2"; 4].join(" | "));
    s.on(deep).drum(Taiko, 0.94, 0.5, "X..X..X.x.x...|X..X..X.x.xxx.");
    s.on(mids).drum(MidDrum, 0.60, 0.5, "x.x.x.xxx.x.xx|x.xxx.x.xxxxxx");
    s.on(seeds).drum(SeedRattle, 0.54, 0.5, "x.x.x.x.x.x.xx");
    s.on(highs).hairpin(0.8, 1.15).drum(HighDrum, 0.44, 0.5, "xoxoxoxoxoxoxx");
    s.on(bass).line(Bass, 0.72, 0, "F#2:3 F#2:1 F#2:3 | F#2:3 F#2:1 A2:3 | G2:3 G2:1 B2:3 | F#2:3 F#2:1 F#2:3 | B2:3 B2:1 B2:3 | B2:3 B2:1 F#2:3 | C3:3 C3:1 G2:3 | B2:3 B2:1 F#2:3");
    s.on(chords).pad(Strings, 0.36, 3, "A3");
    s.on(conch).line(Horn, 0.88, 0, "F#4:4 r:3 | r:4 C#4:1 E4 F#4 | G4:4 r:3 | r:4 A4:1 G4 F#4 | B4:4 r:3 | r:4 F#4:1 A4 B4 | C5:4 r:3 | B4:4 r:3");
    s.on(clay).line(Ocarina, 0.84, 0, "r:4 A5:1 C#6 E6 | C#6:4 r:3 | r:4 D6:1 C#6 B5 | A5:4 r:3 | r:4 F#5:1 A5 B5 | D6:4 r:3 | r:4 G5:1 B5 C6 | B5:4 r:3");
    s.on(chant).line(Choir, 0.78, 0, "F#3+C#4:1 F#3+C#4 r:5 | r:7 | G3+D4:1 G3+D4 r:5 | r:7 | F#3+B3:1 F#3+B3 r:5 | r:7 | G3+C4:1 G3+C4 r:5 | F#3+B3:4 r:3");

    // A fourth higher, and for a moment in the light of the well.
    let rise = "B4:2 B4:1 C5 D5:3 | F#5:2 D5 B4:3 | C5:2 C5:1 D5 E5:3 | D5:2 C5 B4:3 | D5:2 D5:1 E5 F#5:3 | A5:2 F#5 D5:3 | E5:2 E5:1 F#5 G5:3 | F#5:5 r:2
        | A5:2 A5:1 G5 F#5:3 | E5:2 C#5 E5:3 | F#5:2 F#5:1 E5 C#5:3 | D5:2 B4 F#5:3 | G5:2 E5 B4:3 | A4:2 C#5 F#5:3 | G5:4 D5:3 | F#5:5 r:2";
    s.section("city", "Bm | % | C | Bm | D | % | Em | D | % | A | F#m | Bm | Em7 | F#m | G | F#m");
    band(&mut s, 16);
    s.on(air).hit(Cymbal, 0.62, 0.0).hit(Cymbal, 0.48, 56.0).swell_out(0.5);
    s.on(bass).line(
        Bass,
        0.72,
        0,
        "B2:2 B2 F#2:3 | B2:2 B2 D3:3 | C3:2 C3 G2:3 | B2:2 B2 F#2:3 | D3:2 D3 A2:3 | D3:2 D3 F#2:3 | E2:2 E2 B2:3 | D3:2 D3 A2:3
        | D2:2 D2 A2:3 | A2:2 A2 E2:3 | F#2:2 F#2 C#3:3 | B2:2 B2 F#2:3 | E2:2 E2 G2:3 | F#2:2 F#2 A2:3 | G2:2 G2 D3:3 | F#2:2 F#2 C#3:3",
    );
    s.on(conch).octave(-1).line(Horn, 0.92, 0, rise).octave(0).line(Brass, 0.66, 0, rise);
    s.on(clay).line(Ocarina, 0.88, 0, rise);
    s.on(chords).pad(Strings, 0.40, 3, "A3");
    s.on(chant).line(
        Choir,
        0.74,
        0,
        "F#3+D4:7 | F#3+D4:7 | G3+E4:7 | F#3+D4:7 | F#3+D4:7 | A3+F#4:7 | G3+E4:7 | A3+F#4:5 r:2
        | A3+F#4:7 | A3+E4:7 | A3+F#4:7 | B3+F#4:7 | B3+G4:7 | C#4+F#4:7 | B3+G4:7 | C#4+F#4:5 r:2",
    );
    s.on(stabs).line(
        Brass,
        0.68,
        0,
        "B2+F#3+D4:3 r:4 | r:4 B2+F#3+D4:1 r:2 | C3+G3+E4:3 r:4 | r:4 B2+F#3+D4:1 r:2 | D3+A3+F#4:3 r:4 | r:4 D3+A3+F#4:1 r:2 | E3+B3+G4:3 r:4 | D3+A3+F#4:3 r:4
        | D3+A3+F#4:3 r:4 | A2+E3+C#4:3 r:4 | F#2+C#3+A3:3 r:4 | B2+F#3+D4:3 r:4 | E3+B3+G4:3 r:4 | F#2+C#3+A3:3 r:4 | G2+D3+B3:4 r:3 | F#2+C#3+A3:4 r:3",
    );

    parts::fight::edge(&mut s, "F#5 | %", 2, 0.5).line(Tremolo, 0.50, 0, "C#6+F#6:14").line(SeedRattle, 0.50, 0, "D4:4 D4:3 | D4:4 D4:3");
    parts::fight::heart(&mut s, 1.0, "X..x..........");
    parts::fight::ache(&mut s, "F#m | % | % | %", 4, 0.6).line(Choir, 0.50, 0, "F#3+C#4:28").line(Chalumeau, 0.56, 0, "F#2+C#3:27 r:1");
    s
}

fn boss() -> Piece {
    let mut s = Piece::new(Music::Boss, 300.0, 7, "F#m");
    s.db = -1.0;
    s.loops = vec![(0, 24), (24, 48), (48, 72)];
    let prowl = s.layer(Layer::new("prowl", -5.0).rate(Low).cell(2).pan(-0.2).hall(0.3));
    let logs = s.layer(Layer::new("logs", -3.0).cell(2).pan(-0.2).hall(0.25));
    let bass = s.layer(Layer::new("bass", -5.0).rate(Low).hall(0.12));
    let deep = s.layer(Layer::new("deep", -1.0).cell(2).hall(0.3));
    let mids = s.layer(Layer::new("mids", -5.0).cell(2).pan(0.2).hall(0.3).fade(Wounded, 1.3, 0.6));
    let highs = s.layer(Layer::new("highs", -9.0).pan(-0.3).hall(0.2).fade(Wounded, 1.2, 0.5));
    let seeds = s.layer(Layer::new("seeds", -11.0).cell(2).pan(0.35).hall(0.25));
    let air = s.layer(Layer::new("air", -7.0).rate(High).pan(0.1).hall(0.35));
    let growl = s.layer(Layer::new("growl", -3.0).rate(Low).cell(2).pan(0.1).hall(0.35).fade(Wounded, 1.3, 0.5));
    let conch = s.layer(Layer::new("conch", 0.0).cell(2).pan(0.15).hall(0.4).fade(Wounded, 1.3, 0.5).melody());
    let clay = s.layer(Layer::new("clay", -3.0).cell(2).pan(-0.25).hall(0.5));
    let water = s.layer(Layer::new("water", -6.0).pan(-0.3).hall(0.3));
    let choir = s.layer(Layer::new("choir", -3.0).rate(Low).cell(2).wide(0.8).hall(0.55));

    // First it only walks around her. Six bars of paws, one in which nothing moves but dry leaves, and then the leap.
    let paws = "F#2:1 r:1 F#2 r G2 A2 r | F#2:1 r:1 F#2 r C#3 A2 G2";
    s.section("prowl", "F#m | % | % | G | F#m | % | F#5 | F#m | F#m | % | G | % | F#m | % | F#5 | G | Bm | % | C | % | F#m | G | C#5 | C#7b9");
    for (bar, heavier) in [(0, 0.0), (8, 0.08), (16, 0.16)] {
        s.on(prowl).line(SlitDrum, 0.56 + heavier, bar, &[paws; 3].join(" | ")).line(Pizzicato, 0.50 + heavier, bar, &[paws; 3].join(" | "));
        s.on(seeds).line(SeedRattle, 0.40 + heavier, bar, "r:4 C4:1 C4 C#4 | r:7 | r:4 C4:1 C4 C#4 | r:7 | r:4 C4:1 C4 C#4 | r:2 C4:1 C#4 C4 C#4 C4 | D4:4 D4:3 | D4:7");
        s.on(deep).line(Taiko, 0.96, bar + 7, "C4:1 C4 C4 r:1 C4 C4:.5 C4 C4:1");
        s.on(mids).line(MidDrum, 0.80, bar + 7, "r:2 C4:.5 C4 C4 C4 C4 C4 C4 C4 C4 C4");
        s.on(air).hit(Cymbal, 0.60, (bar * 7 + 49) as f32).hit(Gong, 0.44 + heavier, (bar * 7 + 49) as f32);
        s.on(deep).line(BigFrame, 0.60, bar, "C4:7 | r:7 | C4:7 | r:7 | C4:4 C4:3 | C4:2 C4 C4:3");
    }
    s.on(growl).line(LowBrass, 0.56, 0, "r:7 | r:7 | F#2:5 r:2 | G2:5 r:2 | r:7 | r:7 | r:7 | F#2+C#3:2 r:5 | r:7 | F#2:5 r:2 | G2:7 | G2:5 r:2 | r:7 | r:7 | r:7 | G2+D3:2 r:5 | B2:7 | B2:5 r:2 | C3:7 | C3:5 r:2 | F#2:7 | G2:7 | r:7 | C#3+G#3:3 r:4");
    s.on(conch).line(Horn, 0.80, 2, "C#4:2 C#4:1 B3 C#4:3 | B3:5 r:2 | r:7 | r:7 | r:7 | r:7 | F#4:2 F#4:1 E4 F#4:3 | C#4:5 r:2 | D4:2 D4:1 C#4 B3:3 | G4:5 r:2 | r:7 | r:7 | r:7 | r:7 | D4:2 D4:1 C#4 D4:3 | F#4:5 r:2 | E4:2 E4:1 D4 E4:3 | G4:5 r:2 | A4:2 G4 F#4:3 | G4:5 r:2");
    s.on(clay).line(Ocarina, 0.50, 4, "r:4 F#5:1 G5 A5 | C#6:4 r:3 | r:7 | r:7 | r:7 | r:7 | r:7 | r:7 | r:4 F#5:1 G5 A5 | C#6:4 r:3");

    // The floor breaks, water runs along the lines, and it charges: four times, each run longer than the last.
    let charge = "F#4:2 F#4:1 G4 A4:3 | C#5:2 A4 F#4:3 | G4:2 G4:1 A4 B4:3 | D5:2 B4 G4:3 | F#4:2 F#4:1 G4 A4:3 | C#5:2 E5 C#5:3 | D5:2 D5:1 C#5 B4:3 | C#5:5 r:2
        | B4:2 B4:1 C5 D5:3 | F5:2 D5 B4:3 | C5:2 C5:1 D5 E5:3 | G5:2 E5 C5:3 | D5:2 D5:1 E5 F#5:3 | A5:2 F#5 D5:3 | G5:2 G5:1 F#5 E5:3 | F#5:5 r:2
        | F#5:2 F#5:1 G5 A5:3 | F#5:2 A5 C#5:3 | G5:2 A5 B4:3 | A5:2 G5 F#5:3 | D5:4 B4:3 | E5:4 G5:3 | G#5:4 F5:3 | C#5:5 r:2";
    s.section(
        "flood",
        "F#m | % | G | % | F#m | A | Bm | F#m | Bm | Bm7b5 | C | % | D | % | Em | D | F#m | % | G | F#m | Bm | Em | C#7 | %",
    );
    let fury = "X...X.x.X..x..|X...X.x.X.xxxx";
    s.on(air).hit(Cymbal, 0.66, 0.0).hit(Cymbal, 0.52, 56.0).hit(Cymbal, 0.60, 112.0).hit(Gong, 0.50, 112.0).swell_out(0.62);
    s.on(water).arp(Harp, 0.66, "F#2", 0.5, "0! 2 3 4 5 6 7 6 5 4 3 5 4 2").arp(Spiccato, 0.60, "F#3", 0.5, "5! 4 3 2 4 3 2 1 3! 2 1 2 1 0");
    s.on(logs).line(SlitDrum, 0.80, 0, &[LOGS; 12].join(" | "));
    s.on(bass).arp(Bass, 0.76, "E1", 1.0, "0! . 0 . 0! 0 0");
    s.on(deep).drum(Taiko, 0.96, 0.5, fury).drum(BigFrame, 0.60, 1.0, "..t.t.t");
    s.on(mids).drum(MidDrum, 0.62, 0.5, "..x.x.x.x..xo.|..x.x.x.x.xxxx");
    s.on(highs).drum(HighDrum, 0.42, 0.5, "x.oxo.x.oxo.xo");
    s.on(seeds).drum(SeedRattle, 0.50, 0.5, "x.o.x.o.x.o.oo");
    s.on(conch).octave(-1).line(Horn, 0.92, 0, charge).octave(0).line(Brass, 0.74, 0, charge);
    s.on(growl).line(
        LowBrass,
        0.84,
        0,
        "F#2+C#3:3 r:4 | r:7 | G2+D3:3 r:4 | r:7 | F#2+C#3:3 r:4 | A2+E3:3 r:4 | B2+F#3:3 r:4 | F#2+C#3:4 r:3 | B2+F#3:3 r:4 | B2+F3:3 r:4 | C3+G3:3 r:4 | r:7
        | D3+A3:3 r:4 | r:7 | E3+B3:3 r:4 | D3+A3:4 r:3 | F#2+C#3:3 r:4 | r:7 | G2+D3:3 r:4 | F#2+C#3:3 r:4 | B2+F#3:4 r:3 | E3+B3:4 r:3 | C#3+G#3:7 | C#3+G#3:4 r:3",
    );
    s.on(choir).pad(Choir, 0.46, 3, "F#3");

    // In the dark there are only its eyes, and a heart. Then everybody who ever lived here sings against it.
    let chant = "F#3+C#4:1 F#3+C#4 F#3+C#4 G3+D4 A3+E4:3 | F#3+C#4:1 F#3+C#4 r:5 | F#3+C#4:1 F#3+C#4 F#3+C#4 G3+D4 A3+E4:3 | G3+D4:2 F#3+C#4:5
        | B3+F#4:1 B3+F#4 B3+F#4 C4+G4 D4+A4:3 | B3+F#4:1 B3+F#4 r:5 | C4+G4:1 C4+G4 C4+G4 B3+F#4 G3+D4:3 | C#4+G#4:5 r:2";
    s.section("eyes", "F#5 | % | % | G5/F#");
    s.on(seeds).line(SeedRattle, 0.60, 0, "D4:4 D4:3 | D4:4 D4:3 | D4:4 D4:3 | D4:2 D4 D4:1 D4 D4");
    s.on(prowl).line(SlitDrum, 0.60, 0, &[paws; 2].join(" | "));
    s.on(choir).hairpin(0.6, 1.0).line(Choir, 0.60, 0, "F#2+C#3:14 | F#2+C#3+G3:13 r:1");
    s.on(deep).drum(Heart, 0.90, 1.0, "X.x....").line(Taiko, 0.90, 3, "r:2 C4:.5 C4 C4 C4 C4 C4 C4 C4 C4 C4");
    s.on(air).swell_out(0.72);

    s.section("chant", "F#m | % | % | G | Bm | % | C | C#7");
    s.on(air).hit(Cymbal, 0.72, 0.0).hit(Gong, 0.56, 0.0).hit(Cymbal, 0.54, 28.0);
    s.on(choir).line(Choir, 0.94, 0, chant);
    s.on(conch).line(Brass, 0.80, 0, "r:4 A4:3 | r:2 C#5:2 F#5:3 | r:4 A4:3 | B4:2 A4:5 | r:4 D5:3 | r:2 D5:2 F#5:3 | r:4 G5:3 | G#5:5 r:2");
    s.on(growl).line(LowBrass, 0.90, 0, "F#2+C#3:2 F#2+C#3 r:3 | F#2+C#3:2 r:5 | F#2+C#3:2 F#2+C#3 r:3 | G2+D3:2 F#2+C#3:5 | B2+F#3:2 B2+F#3 r:3 | B2+F#3:2 r:5 | C3+G3:2 C3+G3 r:3 | C#3+G#3:5 r:2");
    s.on(logs).line(SlitDrum, 0.84, 0, &["F#2:.5 F#2 C#3:1 F#2:.5 F#2 A2:1 F#2:.5 F#2 C#3:1 B2 | F#2:.5 F#2 C#3:1 F#2:.5 F#2 B2:1 A2:.5 A2 G2:1 F#2"; 4].join(" | "));
    s.on(bass).arp(Bass, 0.78, "E1", 0.5, "0! . 0 0 0! . 0 0 0! . 0 . 0 0");
    s.on(deep).drum(Taiko, 1.0, 0.5, "X..xX..xX.x.xx|X..xX..xX.xxXx").drum(BigFrame, 0.66, 1.0, "t.t.t.t");
    s.on(mids).drum(MidDrum, 0.66, 0.5, "x.x.x.xxx.x.xx|x.xxx.x.xxxxxx");
    s.on(highs).drum(HighDrum, 0.44, 0.5, "xoxoxoxoxoxoxx");
    s.on(seeds).drum(SeedRattle, 0.54, 0.5, "x.x.x.x.x.x.xx");
    s.on(water).arp(Spiccato, 0.64, "F#3", 0.5, "0! 0 1 0 2 0 1 0 3! 2 1 2 1 0");

    s.section("city", "F#m | Aadd9 | D | Bm7 | F#m | A | G6 | F#m | D | A | G | C#7b9");
    s.on(air).hit(Cymbal, 0.72, 0.0).hit(Cymbal, 0.56, 28.0).hit(Cymbal, 0.60, 56.0).swell_out(0.66);
    let song = [FIRST, "A5:2 A5:1 G5 F#5:3 | E5:2 C#5 A5:3 | G5:2 F#5 D5:3 | G#5:4 r:3"].join(" | ");
    s.on(conch).line(Brass, 0.90, 0, &song).octave(-1).line(Horn, 0.90, 0, &song);
    s.on(clay).octave(1).line(Ocarina, 0.90, 0, "C#5:2 C#5:1 B4 C#5:3 | E5:2 C#5 B4:3 | A4:2 A4:1 G4 A4:3 | B4:2 A4 F#4:3");
    s.on(clay).line(Ocarina, 0.90, 4, "C#6:2 C#6:1 B5 C#6:3 | E6:2 C#6 E6:3 | D6:2 C#6 B5:3 | C#6:5 r:2 | D6:2 D6:1 C#6 A5:3 | C#6:2 A5 E6:3 | D6:2 B5 D6:3 | F6:4 r:3");
    s.on(choir).pad(Choir, 0.60, 4, "F#3");
    s.on(growl).line(LowBrass, 0.84, 0, "F#2+C#3:4 r:3 | A2+E3:4 r:3 | D3+A3:4 r:3 | B2+F#3:4 r:3 | F#2+C#3:4 r:3 | A2+E3:4 r:3 | G2+D3:4 r:3 | F#2+C#3:4 r:3 | D3+A3:4 r:3 | A2+E3:4 r:3 | G2+D3:4 r:3 | C#3+G#3:5 r:2");
    s.on(logs).line(SlitDrum, 0.84, 0, &[LOGS; 6].join(" | "));
    s.on(bass).arp(Bass, 0.78, "E1", 0.5, "0! . 0 0 0! . 0 0 0! . 0 . 0 0");
    s.on(deep).drum(Taiko, 1.0, 0.5, "X..xX..xX.x.xx|X..xX..xX.xxXx").drum(BigFrame, 0.66, 1.0, "t.t.t.t");
    s.on(mids).drum(MidDrum, 0.66, 0.5, "x.x.x.xxx.x.xx|x.xxx.x.xxxxxx");
    s.on(highs).drum(HighDrum, 0.44, 0.5, "xoxoxoxoxoxoxx");
    s.on(seeds).drum(SeedRattle, 0.54, 0.5, "x.x.x.x.x.x.xx");
    s.on(water).arp(Spiccato, 0.64, "F#3", 0.5, "0! 1 2 3 2 1 0 1 2! 3 4 3 2 1");

    parts::fight::heart(&mut s, 1.0, "X..x..........");
    s
}
