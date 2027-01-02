//! Drowned streets, reef and tides: a song on a steel drum that creeps up like the tide, a little further with every wave.
//!
//! - Explore (F major with its sixth, 4/4): three notes rock and reach for a fourth. Every line comes to rest on D, the sixth, where nothing
//!   is quite on the ground; only the very last one finds F. In the deep, in D flat, a whale sings the Dawn motif slowly and its calf answers.
//! - Temple (D dorian): the same notes under a dome full of air. Now D is the ground, and the song is twice as slow. In the school the bells
//!   strike the order of the shells: three, one, two, one, three.
//! - Combat (D minor): the waves come faster, over the iron and the drums of a street band, and the whale is angry.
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

/// A boat at its mooring: a bar on the bass, a fifth and an octave.
fn sway(bars: &str) -> String {
    let bar = |bar: &str| {
        let n: Vec<&str> = bar.split_whitespace().collect();
        format!("{}:1.5 {}:.5 {}:1 {}:1", n[0], n[1], n[2], n[1])
    };
    bars.split('|').map(bar).collect::<Vec<String>>().join(" | ")
}

fn explore() -> Piece {
    let song = "F69 | Bbmaj9 | Dm7 | Am7 | Bbmaj9 | Gm7 | C9sus4 | % | F69 | Am7/E | Dm7 | F/C | Bbmaj9 | Bbm6 | Gm7 C9sus4 | F69";
    let tune = "A4:.75 C5:.75 A4:.5 D5:2 | C5:1.5 A4:.5 G4:1.5 r:.5 | C5:.75 D5:.75 C5:.5 F5:2 | E5:1.5 D5:.5 C5:1.5 r:.5
        | D5:.75 F5:.75 D5:.5 A5:2 | G5:1.5 F5:.5 D5:2 | Bb4:.75 D5:.75 Bb4:.5 G4:2 | C5:2.5 r:1.5
        | A4:.75 C5:.75 A4:.5 D5:2 | C5:1.5 A4:.5 G4:1.5 r:.5 | C5:.75 D5:.75 C5:.5 F5:2 | A5:1.5 G5:.5 F5:1.5 r:.5
        | D5:.75 F5:.75 A5:.5 C6:2 | Bb5:1.5 G5:.5 F5:2 | D5:.75 F5:.75 D5:.5 G5:1.5 F5:.5 | D5:3 r:1";
    let rocking = sway(
        "F2 C3 F3 | Bb1 F2 Bb2 | D2 A2 D3 | A1 E2 A2 | Bb1 F2 Bb2 | G1 D2 G2 | C2 G2 C3 | C2 G2 Bb2
        | F2 C3 F3 | E2 A2 E3 | D2 A2 D3 | C2 F2 C3 | Bb1 F2 Bb2 | Bb1 F2 Db3 | G1 D2 C2 | F2 C3 F3",
    );
    let calm = |l: Layer| parts::calm(l).fade(Peril, 0.7, 0.3);
    let mut s = Piece::new(Music::Explore, 80.0, 4, "F");
    s.entries = vec![0, 48];
    let bed = s.layer(parts::calm(Layer::new("bed", -8.0).rest().rate(Low).cell(2).wide(0.8).hall(0.5)).fade(Peril, 1.5, 0.2));
    let stars = s.layer(calm(Layer::new("stars", -8.0).rest().rate(Low).cell(4).pan(0.4).hall(0.65)));
    let pan = s.layer(calm(Layer::new("pan", 0.0).rate(Low).cell(4).pan(-0.12).hall(0.4)).pass(0, 2).melody());
    let choir = s.layer(calm(Layer::new("choir", 0.0).rate(Low).cell(4).wide(0.5).hall(0.5)).pass(1, 2).melody());
    let tide = s.layer(calm(Layer::new("tide", 0.0).rate(Low).cell(4).pan(-0.05).hall(0.45)).melody());
    let echo = s.layer(calm(Layer::new("echo", -6.0).rate(Low).cell(4).pan(0.45).hall(0.5)).fade(Motion, 0.10, 0.40));
    let harp = s.layer(calm(Layer::new("harp", -7.0).pan(-0.4).hall(0.42)).fade(Motion, 0.05, 0.40));
    let bass = s.layer(calm(Layer::new("bass", -6.0).rate(Low).hall(0.15)).fade(Motion, 0.15, 0.50));
    let inner = s.layer(calm(Layer::new("inner", -9.0).rate(Low).cell(4).pan(0.2).wide(0.5).hall(0.5)).fade(Motion, 0.25, 0.55));
    let skins = s.layer(calm(Layer::new("skins", -9.0).pan(0.15).hall(0.25)).fade(Motion, 0.35, 0.70));
    let dust = s.layer(calm(Layer::new("dust", -15.0).rate(High).pan(0.35).hall(0.15)).fade(Motion, 0.55, 0.90));
    let run = s.layer(calm(Layer::new("run", -9.0).pan(-0.25).hall(0.3)).fade(Motion, 0.70, 1.0));

    s.section("sand", "F69 | % | Bbmaj9 | % | F69 | % | Bbmaj9 | C9sus4");
    s.on(bed).pad(Pad, 0.42, 3, "A3");
    s.on(stars).line(Flageolet, 0.44, 0, "r:2 A5:2 | r:4 | r:2 D6:.5 C6:1.5 | r:4 | r:2 A5:2 | r:4 | r:2 D6:.5 F6:1.5 | r:4");
    s.on(tide).line(TongueDrum, 0.50, 0, "r:4 | A4:.75 C5:.75 A4:.5 D5:2 | r:4 | r:4 | r:4 | A4:.75 C5:.75 A4:.5 D5:2 | C5:3 r:1 | r:4");
    s.on(harp).arp(Harp, 0.46, "E2", 0.5, "0 3 5 . 6 . 5 .");
    s.on(bass).line(Bass, 0.50, 4, "F2:4 | F2:4 | Bb1:4 | C2:2.5 G2:.5 C2:1");

    s.section("song", song);
    s.on(bed).pad(Pad, 0.40, 3, "A3");
    s.on(pan).line(TongueDrum, 0.66, 0, tune);
    s.on(choir).octave(-1).line(Choir, 0.62, 0, tune);
    s.on(stars).line(Flageolet, 0.38, 7, "r:2 G5:.5 Bb5:.5 D6:1").line(Flageolet, 0.38, 15, "r:2 A5:.5 C6:.5 D6:1");
    s.on(echo).line(
        TongueDrum,
        0.46,
        0,
        "r:2.5 F4:.5 A4:.5 F4:.5 | r:4 | r:2.5 A4:.5 D5:.5 A4:.5 | r:4 | r:2.5 D5:.5 F5:.5 D5:.5 | r:4 | r:2.5 Bb4:.5 D5:.5 Bb4:.5 | r:4
        | r:2.5 F4:.5 A4:.5 F4:.5 | r:4 | r:2.5 A4:.5 D5:.5 A4:.5 | r:4 | r:2.5 F5:.5 A5:.5 F5:.5 | r:4 | r:4 | r:4",
    );
    s.on(harp).arp(Harp, 0.44, "E2", 0.5, "0 3 5 . 6 . 5 .");
    s.on(bass).line(Bass, 0.56, 0, &rocking);
    s.on(skins).drum(MidDrum, 0.34, 0.25, "x.....o...x.....").drum(Rim, 0.30, 0.25, "......x.....x...");
    s.on(dust).drum(Shaker, 0.34, 0.25, "o.xoo.xoo.xoo.xo");
    s.on(run).arp(Pizzicato, 0.42, "C4", 0.25, "0! . 2 1 . 2 3! . 0 2 . 1 3! . 2 .").drum(Taiko, 0.32, 1.0, "x.ox");

    // Two shoals that trade places.
    s.section("shoals", "F69 | Ebmaj9 | Bbmaj9 | F69 | F69 | Ebmaj9 | Bbmaj9 | C9sus4");
    let (blue, coral) = (["C5:.25 D5 F5:.5 D5:.25 F5 A5:.5", "Bb4:.25 D5 F5:.5 D5:.25 F5 G5:.5"], ["A5:.25 G5 F5:.5 D5:.25 F5 C5:.5", "G5:.25 F5 D5:.5 Bb4:.25 D5 F5:.5"]);
    s.on(tide).line(TongueDrum, 0.56, 0, &format!("{} r:2 | {} r:2 | r:2 {} | r:2 {}", blue[0], blue[1], coral[1], coral[0]));
    s.on(echo).line(TongueDrum, 0.56, 0, &format!("r:2 {} | r:2 {} | {} r:2 | {} r:2", coral[0], coral[1], blue[1], blue[0]));
    s.on(tide).line(TongueDrum, 0.56, 4, &format!("{} r:2 | {} r:2 | r:2 {} | C5:.75 D5:.75 C5:.5 G5:2", blue[0], blue[1], coral[1]));
    s.on(echo).line(TongueDrum, 0.56, 4, &format!("r:2 {} | r:2 {} | {} r:2 | r:4", coral[0], coral[1], blue[1]));
    s.on(bed).pad(Pad, 0.36, 3, "A3");
    s.on(harp).arp(Harp, 0.42, "E2", 0.5, "0 . . 5 . . 4 .");
    s.on(bass).line(Bass, 0.56, 0, &sway("F2 C3 F3 | Eb2 Bb2 Eb3 | Bb1 F2 Bb2 | F2 C3 F3 | F2 C3 F3 | Eb2 Bb2 Eb3 | Bb1 F2 Bb2 | C2 G2 C3"));
    s.on(skins).drum(MidDrum, 0.36, 0.25, "x.....o...x..o..").drum(Rim, 0.32, 0.25, "......x.....x...");
    s.on(dust).drum(Shaker, 0.34, 0.25, "o.xoo.xoo.xoo.xo");
    s.on(run).arp(Pizzicato, 0.42, "C4", 0.25, "0! . 2 1 . 2 3! . 0 2 . 1 3! . 2 .").drum(Taiko, 0.32, 1.0, "x.ox");

    s.section("deep", "Dbmaj9 | % | Fm7 | Bbm9 | Dbmaj9 | % | Fm7 | Bbm9 | Gbmaj9 | % | Dbmaj9/F | Ebm9 | Bbm9 | Gm7b5 | C9sus4 | %");
    s.on(bed).hairpin(1.1, 1.0).pad(Pad, 0.44, 3, "Ab3");
    s.on(tide)
        .line(
            Choir,
            0.66,
            0,
            "Ab3:3 Bb3:1 | C4:3 r:1 | Eb4:2.5 C4:1.5 | Bb3:3 r:1 | r:4 | r:4 | r:4 | r:4
            | Bb3:3 Ab3:1 | Db4:4 | F4:2.5 Eb4:1.5 | Gb4:2 F4:2 | Db4:3 C4:1 | Bb3:4 | C4:3 r:1 | r:4",
        )
        .line(Choir, 0.50, 4, "r:2 Ab4:1.5 Bb4:.5 | C5:2.5 r:1.5 | Eb5:1.5 C5:.5 Ab4:2 | Bb4:2.5 r:1.5")
        .line(Choir, 0.56, 8, "Db5:3 Bb4:1 | F5:3 Db5:1 | Ab5:2.5 F5:1.5 | Gb5:2 Db5:2 | F5:3 Eb5:1 | Db5:4")
        .line(TongueDrum, 0.44, 15, "r:2 G4:.75 Bb4:.75 C5:.5");
    s.on(stars).line(
        Flageolet,
        0.40,
        1,
        "r:2 F5:.5 Ab5:1.5 | r:4 | r:2 F5:.5 C6:1.5 | r:4 | r:4 | r:4 | r:2 Db6:.5 C6:1.5 | r:4 | r:4 | r:4 | r:4 | r:4 | r:4 | r:2 G5:.5 D6:1.5 | r:4",
    );
    s.on(harp).arp(Harp, 0.40, "Db2", 1.0, "0 3 5 6");
    s.on(bass).line(
        Bass,
        0.50,
        0,
        "Db2:4 | Ab1:4 | F2:4 | Bb1:4 | Db2:4 | Ab1:4 | F2:4 | Bb1:4 | Gb1:4 | Db2:4 | F2:4 | Eb2:4 | Bb1:4 | G1:4 | C2:4 | C2:2.5 G2:.5 C2:1",
    );
    s.on(inner).hairpin(0.7, 1.1).line(
        Strings,
        0.42,
        4,
        "F4:4 | Ab4:4 | Ab4:4 | F4:4 | F4:4 | Ab4:4 | Ab4:4 | Bb4:4 | Ab4:4 | G4:4 | F4:4 | G4:4",
    );
    s.on(skins).drum(Taiko, 0.34, 0.5, "x......o|........");

    s.section("slack", "F69 | % | Bbmaj9 | % | F69 | % | Bbmaj9 | C9sus4");
    s.on(bed).pad(Pad, 0.40, 3, "A3");
    s.on(stars).line(Flageolet, 0.44, 0, "r:2 A5:2 | r:4 | r:2 D6:.5 C6:1.5 | r:4 | r:2 A5:2 | r:4 | r:2 D6:.5 F6:1.5 | r:4");
    s.on(tide).line(TongueDrum, 0.44, 3, "r:2 D5+A4:2 | r:4 | r:2 D5+A4:2 | r:4 | r:2 G4:.75 Bb4:.75 C5:.5");
    s.on(bass).line(Bass, 0.44, 0, "F2:4 | r:4 | Bb1:4 | r:4 | F2:4 | r:4 | Bb1:4 | C2:2.5 G2:.5 C2:1");
    s.on(dust).drum(Shaker, 0.26, 0.5, "..o...o.");

    s.section("return", song);
    s.on(bed).pad(Pad, 0.40, 3, "A3");
    s.on(tide)
        .line(
            TongueDrum,
            0.68,
            0,
            "A4:.75 C5:.75 A4:.5 D5:1.5 C5:.5 | C5:1 D5:.5 A4:.5 G4:1.5 r:.5 | C5:.75 D5:.75 C5:.5 F5:1.5 G5:.5 | E5:1.5 D5:.5 C5:1.5 r:.5
            | D5:.75 F5:.75 D5:.5 A5:2 | G5:.75 A5:.75 F5:.5 D5:2 | Bb4:.75 D5:.75 Bb4:.5 G4:2 | C5:2.5 r:1.5
            | A4:.75 C5:.75 A4:.5 D5:2 | C5:1.5 A4:.5 G4:1.5 r:.5 | C5:.75 D5:.75 C5:.5 F5:2 | A5:.75 Bb5:.75 A5:.5 F5:1.5 r:.5
            | D5:.75 F5:.75 A5:.5 C6:2 | Bb5:1.5 G5:.5 F5:2 | D5:.75 F5:.75 D5:.5 G5:1.5 E5:.5 | F5:3 r:1",
        )
        .line(Choir, 0.44, 8, "F4:4 | E4:4 | F4:4 | F4:4 | A4:4 | G4:4 | F4:2 G4:2 | A4:3 r:1");
    s.on(inner).line(
        Strings,
        0.44,
        0,
        "A3:4 | D4:4 | F4:4 | E4:4 | D4:4 | Bb3:4 | D4:4 | G4:4 | F4:4 | G4:4 | A4:4 | C5:4 | A4:4 | G4:4 | D4:2 Bb3:2 | A3:4",
    );
    s.on(echo).line(TongueDrum, 0.44, 7, "r:2.5 D5:.5 F5:.5 D5:.5").line(TongueDrum, 0.44, 15, "r:1.5 A4:.75 C5:.75 D5:1");
    s.on(stars).line(Flageolet, 0.38, 3, "r:2 E6:.5 C6:1.5").line(Flageolet, 0.38, 11, "r:2 A5:.5 C6:1.5");
    s.on(harp).arp(Harp, 0.44, "E2", 0.5, "0 3 5 6 7 6 5 3");
    s.on(bass).line(Bass, 0.56, 0, &rocking);
    s.on(skins).drum(MidDrum, 0.36, 0.25, "x.....o...x.....|x.....o...x..oo.").drum(Rim, 0.30, 0.25, "......x.....x...");
    s.on(dust).drum(Shaker, 0.34, 0.25, "o.xoo.xoo.xoo.xo");
    s.on(run).arp(Pizzicato, 0.42, "C4", 0.25, "0! . 2 1 . 2 3! . 0 2 . 1 3! . 2 .").drum(Taiko, 0.32, 1.0, "x.ox");

    // F, G, B flat and C belong to the song and to the deep.
    parts::edge(&mut s, "C5 | % | % | %", 2, 0.6)
        .line(Glass, 0.56, 0, "C6+G5:4 | Bb5+F5:4 | C6+G5:4 | C6+F5:4")
        .line(Flageolet, 0.40, 0, "r:1.5 C6:.25 C6 r:2 | r:2.75 G5:.25 G5 r:.75 | r:1.5 C6:.25 C6 r:2 | r:.75 F6:.25 C6 r:2.75");
    parts::heart(&mut s, 0.5, "X.x.....");

    // Crabs under the stalls, and the whale far below them.
    parts::hunted(&mut s, "Dm | % | % | %", 2, 0.3).line(
        Marimba,
        0.56,
        0,
        "D3:.25 r D3 D3 r F3 D3 r D3 r Eb3 D3 r:1 | D3:.25 r D3 D3 r F3 D3 r Ab3 G3 F3 r Eb3:.5 r:.5
        | D3:.25 r D3 D3 r F3 D3 r D3 r Eb3 D3 r:1 | D3:.25 r D3 D3 r A3 Ab3 r G3 r F3 Eb3 r:1",
    );
    parts::drone(&mut s, 4, 0.5).line(Choir, 0.50, 0, "D3+A3:8 | D3+Bb3:8").line(Strings, 0.40, 0, "D2:16").drum(Taiko, 0.36, 0.5, "x.....o.");
    parts::chase(&mut s, 2, 0.3)
        .drum(MidDrum, 0.54, 0.25, "x..x..x.x..x.xx.")
        .drum(HighDrum, 0.40, 0.25, "..o.xo..o.o.x.oo")
        .drum(Taiko, 0.56, 1.0, "X.x.")
        .line(Anvil, 0.24, 0, "r:.5 C#4:.5 r:.5 C#4:.5 r:.5 C#4:.5 C#4:.5 C#4:.5 | r:.5 C#4:.5 r:.5 C#4:.5 r:.5 C#4:.5 C#4:.5 C#4:.5 | r:4 | r:4")
        .line(LowBrass, 0.62, 2, "D3:2.5 Eb3:.5 D3:1 | A2:4");

    parts::glow(&mut s, "C5 | % | % | %", 4)
        .line(Chime, 0.42, 0, "C6:.75 F6 G6:1.5 r:1 | r:1.5 Bb6:.5 G6:2 | F6:.75 G6 C7:1.5 r:1 | r:1.5 G6:.5 F6:2")
        .octave(-1)
        .line(Harp, 0.38, 0, "C6:.75 F6 G6:1.5 r:1 | r:1.5 Bb6:.5 G6:2 | F6:.75 G6 C7:1.5 r:1 | r:1.5 G6:.5 F6:2");
    parts::voices(&mut s, 4).line(Choir, 0.36, 0, "F3+C5:4 | C5+G5:4 | F3+C5:8");

    parts::ache(&mut s, "Dm | Bbmaj7/D | Gm6/D | A7sus4/D", 4, 0.6)
        .pad(Pad, 0.42, 3, "F3")
        .line(Strings, 0.36, 0, "D2:16")
        .line(Choir, 0.60, 0, "A3:1 C4:1 A3:2 | D4:3 A3:1 | Bb3:1.5 A3:.5 G3:2 | E3:3 r:1");
    s
}

fn temple() -> Piece {
    let calm = |l: Layer| parts::calm(l).fade(Peril, 0.8, 0.4);
    let mut s = Piece::new(Music::Temple, 68.0, 4, "Dm");
    let bed = s.layer(parts::calm(Layer::new("bed", -7.0).rest().rate(Low).cell(2).wide(0.8).hall(0.65)).fade(Peril, 1.5, 0.2));
    let drops = s.layer(calm(Layer::new("drops", -7.0).rest().rate(Low).cell(4).pan(0.35).hall(0.75)));
    let pan = s.layer(calm(Layer::new("pan", 0.0).rate(Low).cell(4).pan(-0.15).hall(0.65)).melody());
    let whale = s.layer(calm(Layer::new("whale", -4.0).rate(Low).cell(4).wide(0.6).hall(0.7)));
    let harp = s.layer(calm(Layer::new("harp", -8.0).pan(-0.4).hall(0.55)).fade(Motion, 0.10, 0.45));
    let echo = s.layer(calm(Layer::new("echo", -8.0).rate(Low).cell(4).pan(0.5).hall(0.75)).fade(Motion, 0.20, 0.50));
    let pulse = s.layer(calm(Layer::new("pulse", -6.0).rate(Low).pan(0.1).hall(0.35)).fade(Motion, 0.30, 0.65));
    let skins = s.layer(calm(Layer::new("skins", -8.0).hall(0.5)).fade(Motion, 0.45, 0.80));
    let low = "0 . . 3 . . 2 .";

    s.section("bubble", "Dm9 | % | G/D | %");
    s.on(bed).pad(Pad, 0.44, 3, "A3").line(Strings, 0.30, 0, "D2:8 | D2:8");
    s.on(drops).line(Flageolet, 0.50, 0, "r:1 D6:3 | r:2.5 A5:1.5 | r:1 B5:3 | r:4");
    s.on(pulse).arp(Pizzicato, 0.44, "D2", 0.5, "0 . . . . . 2 .");
    s.on(skins).drum(FrameDrum, 0.32, 0.5, "x.......");

    s.section("mural", "Dm9 | % | Am7 | G | Bbmaj9 | Dm7/A | Gm9 | A7sus4");
    s.on(bed).pad(Pad, 0.42, 3, "A3").arp(Strings, 0.32, "D2", 4.0, "0");
    s.on(pan).line(
        TongueDrum,
        0.60,
        0,
        "A4:1.5 C5:1.5 A4:1 | D5:4 | C5:3 A4:1 | G4:3 r:1 | C5:1.5 D5:1.5 C5:1 | F5:4 | D5:3 Bb4:1 | A4:3 r:1",
    );
    s.on(echo).line(TongueDrum, 0.44, 0, "r:4 | r:1 A4:1.5 D5:1.5 | r:4 | r:1 D5:1.5 B4:1.5 | r:4 | r:1 C5:1.5 F5:1.5 | r:4 | r:1 E5:1.5 D5:1.5");
    s.on(harp).arp(Harp, 0.40, "D3", 0.5, "0 . 3 . 4 . 5 .");
    s.on(pulse).arp(Pizzicato, 0.46, "D2", 0.5, low);
    s.on(skins).drum(FrameDrum, 0.36, 0.5, "x..t..o.");

    // Three, one, two, one, three: the order in which the whale of the mural takes the shells.
    s.section("school", "Dm9 | Bbmaj9 | Dm9 | Em7b5 | Gm9 | Dm7/F | Ebmaj9 | A7sus4");
    s.on(bed).pad(Pad, 0.40, 3, "A3").arp(Strings, 0.34, "D2", 4.0, "0");
    s.on(pan).line(TongueDrum, 0.58, 0, "F5:1 D5:1 E5:1 D5:1 | F5:3 r:1 | F5:1 D5:1 E5:1 D5:1 | Bb4:3 r:1 | G5:1 D5:1 F5:1 D5:1 | A5:3 r:1 | G5:1.5 F5:.5 D5:2 | E5:3 r:1");
    s.on(drops).line(Flageolet, 0.44, 1, "r:2 F6:.5 D6:1.5 | r:4 | r:2 D6:.5 Bb5:1.5 | r:4 | r:2 A5:.5 F6:1.5 | r:4 | r:2 A5:.5 E6:1.5");
    s.on(whale).line(Choir, 0.50, 0, "D4:4 | C4:4 | A3:4 | G3:4 | Bb3:4 | C4:4 | Bb3:4 | A3:2 G3:2");
    s.on(harp).arp(Harp, 0.38, "D3", 0.5, "0 . . 4 . . 3 .");
    s.on(pulse).arp(Pizzicato, 0.46, "D2", 0.5, low);
    s.on(skins).drum(FrameDrum, 0.36, 0.5, "x..t..o.").drum(Rim, 0.24, 0.25, "..............o.");

    // Light falls through the water: the song in its own key.
    s.section("light", "F69 | % | Dm9 | Am7 | Bbmaj9 | % | C9sus4 | A7sus4");
    s.on(bed).hairpin(0.9, 1.1).pad(Pad, 0.42, 3, "A3").arp(Strings, 0.34, "D2", 4.0, "0");
    s.on(pan).line(TongueDrum, 0.64, 0, "A4:1.5 C5:1.5 A4:1 | D5:4 | C5:1.5 D5:1.5 C5:1 | E5:3 r:1 | D5:1.5 F5:1.5 D5:1 | A5:3 G5:1 | F5:1.5 D5:1.5 C5:1 | D5:3 r:1");
    s.on(whale).hairpin(0.8, 1.1).line(Choir, 0.52, 0, "F3:3 G3:1 | A3:4 | F3:3 A3:1 | C4:4 | D4:3 C4:1 | F4:4 | G4:2 F4:2 | E4:4");
    s.on(echo).line(TongueDrum, 0.44, 1, "r:1 F4:1.5 A4:1.5 | r:4 | r:1 C5:1.5 E5:1.5 | r:4 | r:1 D5:1.5 F5:1.5 | r:4 | r:1 A4:1.5 D5:1.5");
    s.on(harp).arp(Harp, 0.42, "D3", 0.5, "0 2 4 5 6 5 4 2");
    s.on(pulse).arp(Pizzicato, 0.46, "D2", 0.5, low);
    s.on(skins).drum(FrameDrum, 0.38, 0.5, "x..t..o.").drum(Taiko, 0.30, 1.0, "x...");

    s.section("still", "Dm9 | % | G/D | Dm9");
    s.on(bed).hairpin(1.0, 0.8).pad(Pad, 0.44, 3, "A3").line(Strings, 0.30, 0, "D2:8 | D2:8");
    s.on(drops).line(Flageolet, 0.50, 0, "r:1 D6:3 | r:2.5 A5:1.5 | r:1 B5:3 | r:4");
    s.on(pan).line(TongueDrum, 0.44, 1, "r:2 F5:1 D5:1 | r:4 | A4+D5:3 r:1");
    s.on(pulse).arp(Pizzicato, 0.44, "D2", 0.5, "0 . . . . . 2 .");

    parts::edge(&mut s, "Dm | %", 2, 0.7)
        .line(Glass, 0.56, 0, "D6+A5:4 | D6+G5:4")
        .line(Flageolet, 0.40, 0, "r:1.5 D6:.25 D6 r:2 | r:2.75 A5:.25 A5 r:.75");
    parts::heart(&mut s, 0.5, "X.x.....");
    parts::hunted(&mut s, "Dm | %", 2, 0.4).line(
        Marimba,
        0.56,
        0,
        "D3:.25 r D3 D3 r F3 D3 r D3 r Eb3 D3 r:1 | D3:.25 r D3 D3 r F3 D3 r Ab3 G3 F3 r Eb3:.5 r:.5",
    );
    parts::drone(&mut s, 2, 0.6).line(Choir, 0.50, 0, "D3+A3:4 | D3+Bb3:4").line(Strings, 0.40, 0, "D2:8").drum(Taiko, 0.36, 0.5, "x.....o.");
    parts::chase(&mut s, 2, 0.4)
        .drum(MidDrum, 0.54, 0.25, "x..x..x.x..x.xx.")
        .drum(HighDrum, 0.40, 0.25, "..o.xo..o.o.x.oo")
        .drum(Taiko, 0.56, 1.0, "X.x.")
        .line(LowBrass, 0.62, 0, "D3:2.5 Eb3:.5 D3:1 | A2:4");
    parts::glow(&mut s, "D5 | % | % | %", 4)
        .line(Chime, 0.42, 0, "D6:.75 G6 A6:1.5 r:1 | r:1.5 D7:.5 A6:2 | G6:.75 A6 D7:1.5 r:1 | r:1.5 A6:.5 G6:2")
        .octave(-1)
        .line(Harp, 0.38, 0, "D6:.75 G6 A6:1.5 r:1 | r:1.5 D7:.5 A6:2 | G6:.75 A6 D7:1.5 r:1 | r:1.5 A6:.5 G6:2");
    parts::voices(&mut s, 4).line(Choir, 0.36, 0, "D4+A4+D5:8 | D4+G4+D5:8");
    parts::ache(&mut s, "Dm | Bbmaj7/D | Gm6/D | A7sus4/D", 4, 0.6)
        .pad(Pad, 0.42, 3, "F3")
        .line(Strings, 0.36, 0, "D2:16")
        .line(Choir, 0.60, 0, "A3:1 C4:1 A3:2 | D4:3 A3:1 | Bb3:1.5 A3:.5 G3:2 | E3:3 r:1");
    s
}

fn combat() -> Piece {
    let waves = "0! . 2 3! . 2 4! . 0 2 . 3! . 2 4! .";
    let mut s = Piece::new(Music::Combat, 120.0, 4, "Dm");
    s.loops = vec![(4, 44)];
    let ostinato = s.layer(Layer::new("ostinato", -4.0).pan(-0.25).hall(0.25));
    let bass = s.layer(Layer::new("bass", -5.0).rate(Low).hall(0.1));
    let taiko = s.layer(Layer::new("taiko", -3.5).hall(0.2).fade(Danger, -0.4, 0.30));
    let skins = s.layer(Layer::new("skins", -5.0).hall(0.2).pan(0.15).fade(Danger, 0.10, 0.40).fade(Wounded, 1.3, 0.6));
    let iron = s.layer(Layer::new("iron", -13.0).rate(High).pan(0.35).hall(0.15).fade(Danger, 0.30, 0.60).fade(Wounded, 1.2, 0.5));
    let air = s.layer(Layer::new("air", -9.0).rate(High).pan(0.1).hall(0.25).fade(Danger, 0.05, 0.40));
    let lead = s.layer(Layer::new("lead", 0.0).cell(2).pan(-0.05).hall(0.3).fade(Danger, -0.2, 0.35).fade(Wounded, 1.2, 0.5).melody());
    let mallets = s.layer(Layer::new("mallets", -5.0).cell(2).pan(-0.3).hall(0.3).fade(Danger, 0.20, 0.50).fade(Wounded, 1.2, 0.5));
    let whale = s.layer(Layer::new("whale", -2.0).rate(Low).cell(2).pan(0.25).hall(0.4).fade(Danger, 0.35, 0.65).fade(Wounded, 1.1, 0.5));
    let chords = s.layer(Layer::new("chords", -8.0).rate(Low).wide(0.8).hall(0.4).fade(Danger, -0.4, 0.3));
    let choir = s.layer(Layer::new("choir", -5.0).rate(Low).cell(2).wide(0.8).hall(0.5).fade(Danger, 0.60, 0.90));
    let stabs = s.layer(Layer::new("stabs", -5.0).pan(0.1).hall(0.3).fade(Danger, 0.70, 0.95));
    let (street, rolls) = ("x..x..x.x..x..x.|x..x..x.x..xx.xx", "..o...x...o.x.oo");

    s.section("surge", "Dm | % | Bb | C");
    s.on(air).hit(Cymbal, 0.58, 0.0);
    s.on(ostinato).arp(Spiccato, 0.64, "D3", 0.25, waves);
    s.on(bass).arp(Bass, 0.70, "C2", 0.25, "0! . . 0 . . 2 . 0! . . 0 . . 2 .");
    s.on(taiko).drum(Taiko, 0.90, 0.25, "X...x...X...x.x.");
    s.on(skins).drum(MidDrum, 0.56, 0.25, street).drum(HighDrum, 0.40, 0.25, rolls);
    s.on(iron).line(Anvil, 0.50, 0, &["r:.5 C#4:.25 C#4 r:.5 C#4:.25 C#4 r:.5 C#4:.25 C#4 r:.5 C#4:.25 C#4"; 4].join(" | "));
    s.on(chords).pad(Strings, 0.38, 3, "A3");
    s.on(stabs).line(Brass, 0.66, 0, "D3+A3+D4:.5 r:1 A3+D4:.5 r:2 | r:4 | Bb2+F3+D4:.5 r:1 F3+D4:.5 r:2 | C3+G3+E4:.5 r:1 G3+E4:.5 r:2");

    let tune = "A4:.75 C5:.75 A4:.5 D5:2 | F5:1.5 E5:.5 C5:1.5 r:.5 | C5:.75 D5:.75 C5:.5 F5:2 | G5:1.5 F5:.5 D5:1.5 r:.5
        | D5:.75 F5:.75 D5:.5 A5:2 | G5:.75 A5:.75 G5:.5 E5:2 | F5:.75 G5:.75 F5:.5 D5:1 Bb4:1 | C#5:3 r:1
        | A4:.75 C5:.75 A4:.5 D5:2 | F5:1.5 E5:.5 C5:1.5 r:.5 | C5:.75 D5:.75 C5:.5 F5:2 | G5:1.5 A5:.5 G5:1.5 r:.5
        | D5:.75 F5:.75 A5:.5 C6:2 | Bb5:1.5 A5:.5 G5:2 | A5:.75 G5:.75 F5:.5 E5:1 C#5:1 | D5:3 r:1";
    s.section("waves", "Dm | Am7 | Bbmaj7 | Gm7 | Dm | C | Bbmaj7 | A7 | Dm | Am7 | Bbmaj7 | C | Dm7 | Gm7 | A7 | Dm");
    s.on(air).hit(Cymbal, 0.55, 0.0).swell_out(0.5);
    s.on(lead).hairpin(0.85, 1.0).line(TongueDrum, 0.88, 0, tune);
    s.on(mallets).octave(1).line(Marimba, 0.76, 0, tune);
    s.on(whale).line(
        LowBrass,
        0.66,
        0,
        "r:4 | r:2 A2:2 | r:4 | r:2 G2:1 D3:1 | r:4 | r:2 C3:2 | r:4 | A2:1.5 C#3:.5 E3:2
        | r:4 | r:2 A2:2 | r:4 | r:2 C3:1 E3:1 | F3:4 | D3:4 | E3:2 C#3:2 | D3:3 r:1",
    );
    s.on(chords).pad(Strings, 0.36, 3, "A3");
    s.on(ostinato).arp(Spiccato, 0.60, "D3", 0.25, waves);
    s.on(bass).arp(Bass, 0.70, "C2", 0.25, "0! . . 0 . . 2 . 0! . . 0 . . 2 .");
    s.on(taiko).drum(Taiko, 0.86, 0.25, "X...x...X...x...|X...x...X...x.xx");
    s.on(skins).drum(MidDrum, 0.54, 0.25, street).drum(HighDrum, 0.40, 0.25, rolls);
    s.on(iron).line(Anvil, 0.48, 0, &["r:.5 C#4:.25 C#4 r:.5 C#4:.25 C#4 r:.5 C#4:.25 C#4 r:.5 C#4:.25 C#4"; 16].join(" | "));
    s.on(stabs).line(Brass, 0.66, 0, &["r:2 D3+A3+D4:.75 D3+A3+F4:.75 r:.5 | r:4 | r:2 Bb2+F3+D4:.75 Bb2+F3+D4:.75 r:.5 | r:4"; 2].join(" | "));
    s.on(stabs).line(Brass, 0.66, 12, "D3+A3+F4:1.5 r:2.5 | G2+D3+Bb3:1.5 r:2.5 | A2+E3+C#4:2 r:2 | D3+A3+D4:.5 r:3.5");

    // The whale comes up, and the drums run away under it.
    s.section("undertow", "Gm | % | Dm/F | % | Ebmaj7 | % | Dm | % | Gm7 | Bb | A7sus4 | A7");
    s.on(air).hit(Cymbal, 0.45, 0.0).swell_out(0.62);
    s.on(whale).line(
        LowBrass,
        0.84,
        0,
        "D3:3 Eb3:1 | D3:2 Bb2:2 | F3:3 G3:1 | F3:2 D3:2 | G3:3 F3:1 | Eb3:2 D3:2 | A2:4 | r:4 | Bb2:3 D3:1 | F3:3 Bb3:1 | A3:4 | C#3:4",
    );
    s.on(lead).line(
        TongueDrum,
        0.80,
        0,
        "r:4 | r:1 G5:.25 F5 D5:.5 F5:.25 G5 Bb5:.5 D5:1 | r:4 | r:1 F5:.25 E5 D5:.5 E5:.25 F5 A5:.5 D5:1
        | r:4 | r:1 G5:.25 F5 Eb5:.5 F5:.25 G5 Bb5:.5 G5:1 | r:1 F5:.25 E5 D5:.5 E5:.25 F5 A5:.5 F5:1 | D5:.75 F5:.75 A5:.5 D5:2
        | Bb4:.75 D5:.75 G5:.5 Bb5:2 | Bb4:.75 D5:.75 F5:.5 Bb5:2 | A5:.75 G5:.75 E5:.5 D5:.75 E5:.75 G5:.5 | A5:1.5 G5:.5 E5:1 C#5:1",
    );
    s.on(mallets).line(Marimba, 0.60, 0, &["G4:.25 D5 Bb4 D5 G4 D5 Bb4 D5 G4 D5 Bb4 D5 G4 D5 Bb4 D5"; 2].join(" | "));
    s.on(mallets).line(Marimba, 0.60, 2, &["F4:.25 D5 A4 D5 F4 D5 A4 D5 F4 D5 A4 D5 F4 D5 A4 D5"; 2].join(" | "));
    s.on(mallets).line(Marimba, 0.60, 4, &["G4:.25 D5 Bb4 D5 G4 D5 Bb4 D5 G4 D5 Bb4 D5 G4 D5 Bb4 D5"; 2].join(" | "));
    s.on(mallets).line(Marimba, 0.60, 6, &["F4:.25 D5 A4 D5 F4 D5 A4 D5 F4 D5 A4 D5 F4 D5 A4 D5"; 2].join(" | "));
    s.on(mallets).line(Marimba, 0.60, 8, &["G4:.25 D5 Bb4 D5 G4 D5 Bb4 D5 G4 D5 Bb4 D5 G4 D5 Bb4 D5"; 2].join(" | "));
    s.on(mallets).line(Marimba, 0.60, 10, &["G4:.25 E5 A4 E5 G4 E5 A4 E5 G4 E5 A4 E5 G4 E5 A4 E5"; 2].join(" | "));
    s.on(ostinato).arp(Spiccato, 0.58, "D3", 0.25, "0! . . 0! . . 2! . 0! . . 2! . . 3! .");
    s.on(bass).arp(Bass, 0.70, "C2", 0.5, "0! . . . 0 . . 0");
    s.on(taiko).drum(Taiko, 0.88, 0.25, "X.....X.......x.|X.....X...x.x.x.");
    s.on(skins).drum(MidDrum, 0.48, 0.25, "..x...x...x...x.|..x...x...x.x.xx");
    s.on(iron).line(Anvil, 0.46, 0, &["r:1 C#4:1 r:1 C#4:1"; 12].join(" | "));
    s.on(chords).pad(Strings, 0.40, 3, "A3");

    let breaker = "A4:.75 C5:.75 F5:.5 A5:2 | G5:1.5 F5:.5 E5:2 | D5:.75 F5:.75 A5:.5 C6:2 | Bb5:1.5 A5:.5 F5:2
        | A5:.75 G5:.75 F5:.5 G5:2 | E5:.75 G5:.75 E5:.5 C5:2 | D5:.75 F5:.75 D5:.5 A5:2 | G5:1.5 F5:.5 D5:2
        | Bb4:.75 D5:.75 F5:.5 A5:2 | G5:1.5 A5:.5 Bb5:2 | A5:.75 G5:.75 E5:.5 D5:2 | C#5:2 E5:1 G5:1";
    s.section("breaker", "F | C/E | Dm7 | Bbmaj7 | F/A | C | Dm | Gm7 | Bbmaj7 | Gm7 | A7sus4 | A7");
    s.on(air).hit(Cymbal, 0.60, 0.0).hit(Cymbal, 0.44, 32.0);
    s.on(lead).line(TongueDrum, 0.92, 0, breaker);
    s.on(mallets).octave(1).line(Marimba, 0.76, 0, breaker);
    s.on(whale).line(LowBrass, 0.72, 0, "F3:4 | E3:4 | D3:4 | Bb2:2 D3:2 | A2:4 | C3:4 | D3:4 | G2:2 Bb2:2 | Bb2:4 | G2:2 D3:2 | E3:2 D3:2 | C#3:4");
    s.on(choir).pad(Choir, 0.50, 4, "A3");
    s.on(chords).pad(Strings, 0.38, 3, "A3");
    s.on(ostinato).arp(Spiccato, 0.60, "D3", 0.25, waves);
    s.on(bass).arp(Bass, 0.72, "C2", 0.25, "0! . . 0 . . 2 . 0! . . 0 . . 2 .");
    s.on(taiko).drum(Taiko, 0.90, 0.25, "X...x...X...x...|X...x...X...x.xx");
    s.on(skins).drum(MidDrum, 0.56, 0.25, street).drum(HighDrum, 0.42, 0.25, rolls);
    s.on(iron).line(Anvil, 0.48, 0, &["r:.5 C#4:.25 C#4 r:.5 C#4:.25 C#4 r:.5 C#4:.25 C#4 r:.5 C#4:.25 C#4"; 12].join(" | "));
    s.on(stabs).line(Brass, 0.62, 0, "F3+A3+C4:3 r:1 | E3+G3+C4:3 r:1 | D3+A3+F4:3 r:1 | Bb2+F3+D4:3 r:1 | A2+F3+C4:3 r:1 | C3+G3+E4:3 r:1 | D3+A3+F4:3 r:1 | G2+D3+Bb3:3 r:1 | Bb2+F3+D4:3 r:1 | G2+D3+Bb3:3 r:1 | A2+E3+D4:3 r:1 | A2+E3+C#4:.75 A3+C#4:.75 A3+C#4:.5 r:2");

    parts::fight::edge(&mut s, "D5 | %", 2, 0.5).line(Tremolo, 0.44, 0, "A5+D6:8").line(Glass, 0.60, 0, "D6+A5:4 | D6+G5:4");
    parts::fight::heart(&mut s, 0.5, "X.x.....");
    parts::fight::ache(&mut s, "Dm | % | % | %", 4, 0.6).line(Choir, 0.50, 0, "A3:2 C4:2 | D4:4 | A3:4 | D3+A3:4").line(Strings, 0.44, 0, "D2:16");
    s
}
