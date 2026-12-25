//! Original score. Every piece is built on the "Dawn" motif, scale degrees `1. 2 3 - | 5. 3 2 -`:
//!
//! - Title (D major): the motif over IV-V-iii-vi. The phrase never rests on the tonic; it keeps asking.
//! - Explore (G major, 3/4): the motif at half speed, with a detour through B flat in the strings.
//! - Temple (D dorian): the motif in minor, on bells, over chords that slide by thirds.
//! - Combat (D minor): the motif as a horn call; its major form breaks through in the last section.
//! - Boss (C minor): the motif corrupted with a flat second and fifth, answered by the pure one in E flat.
//! - Victory (D major): the title phrase, at last with its full cadence.
//!
//! Notation: see `score`.
use super::{instruments::Inst::*, score::Song};
use crate::types::Music;

pub const MUSIC: [Music; 7] =
    [Music::None, Music::Title, Music::Explore, Music::Temple, Music::Combat, Music::Boss, Music::Victory];

pub fn compose(m: Music) -> Song {
    match m {
        Music::None => Song::new(60.0, 4),
        Music::Title => title(),
        Music::Explore => explore(),
        Music::Temple => temple(),
        Music::Combat => combat(),
        Music::Boss => boss(),
        Music::Victory => victory(),
    }
    .finish()
}

fn title() -> Song {
    let broken = "0 2 4 5 6 5 4 2";
    let mut s = Song::new(72.0, 4);

    s.section("Gmaj7 | A/G | Gmaj7 | A/G").hairpin(0.75, 1.0).arp(Piano, 0.42, "G2", 0.5, broken).pad(Pad, 0.40, 3, "D4").line(
        Celesta,
        0.34,
        0,
        "r:2 D6:.75 E6:.25 F#6:1 | E6:2 r:2 | r:2 F#6:.75 E6:.25 D6:1 | E6:2 r:2",
    );

    s.section("Gmaj7 | A7 | F#m7 | Bm7 | Em7 | F#m7 | Gmaj7 | A7sus4 A7")
        .lead(
            Piano,
            0.72,
            "D5:1.5 E5:.5 F#5:2 | A5:1.5 F#5:.5 E5:2 | C#5:1.5 D5:.5 E5:1 A5:1 | F#5:3 D5:.5 E5:.5
            | G5:1.5 F#5:.5 E5:1 B4:1 | A5:1.5 E5:.5 C#5:2 | B5:1.5 A5:.5 F#5:1 D5:1 | E5:3 r:1",
        )
        .arp(Piano, 0.36, "E2", 0.5, broken)
        .pad(Pad, 0.34, 3, "A3");

    s.section("Gmaj7 | A7 | F#m7 | Bm7 | Em7 | A7 | Bm7 | Bm7/A")
        .lead(
            Piano,
            0.76,
            "D5:1.5 E5:.5 F#5:2 | A5:1.5 B5:.5 A5:1 E5:1 | C#5:1.5 D5:.5 E5:1 A5:1 | F#5:3 F#5:1
            | G5:1.5 F#5:.5 E5:1 G5:1 | E5:1 C#5:1 E5:1 A5:1 | F#5:1.5 E5:.5 D5:2 | D5:3 r:1",
        )
        .arp(Piano, 0.38, "E2", 0.5, broken)
        .hairpin(0.7, 1.0)
        .pad(Strings, 0.40, 4, "A3")
        .arp(Strings, 0.42, "E2", 1.0, "0 _ _ _")
        .line(Celesta, 0.30, 3, "r:1 B5:.5 D6:.5 F#6:2")
        .line(Celesta, 0.30, 7, "r:1 A5:.5 D6:.5 F#6:2");

    s.section("Bm7 | F#m7 | G | D/F# | Em7 | Bm7 | Cadd9 | A7sus4 A7")
        .lead(
            Flute,
            0.66,
            "F#5:1 A5:1 B5:2 | A5:2 C#6:1.5 B5:.5 | B5:3 A5:.5 G5:.5 | F#5:1 A5:1 D6:2
            | B5:1.5 A5:.5 G5:1 E5:1 | F#5:1.5 G5:.5 A5:1 D5:1 | G5:1 E5:1 D5:1 E5:1 | E5:2 G5:1 A5:1",
        )
        .line(Horn, 0.38, 0, "D4:4 | C#4:4 | D4:2 B3:2 | A3:4 | B3:2 G3:2 | A3:4 | G3:4 | D4:2 C#4:2")
        .arp(Harp, 0.46, "B2", 0.5, "0 2 4 6 7 6 4 2")
        .arp(Bass, 0.50, "E1", 1.0, "0 _ _ .")
        .hairpin(0.8, 1.1)
        .pad(Strings, 0.36, 4, "F#3")
        .swell_out(0.40);

    s.section("Gmaj7 | A7 | F#m7 | Bm7 | Em7 | F#m7 | Gmaj7 Gm6 | A7sus4 A7")
        .hit(Cymbal, 0.40, 0.0)
        .hit(Taiko, 0.35, 0.0)
        .hairpin(1.05, 0.75);
    let song = "D5:1.5 E5:.5 F#5:2 | A5:1.5 F#5:.5 E5:2 | C#5:1.5 D5:.5 E5:1 A5:1 | F#5:3 D5:.5 E5:.5
        | G5:1.5 F#5:.5 E5:1 B4:1 | A5:1.5 E5:.5 C#5:2 | B5:2 Bb5:2 | A5:3 r:1";
    s.lead(Violins, 0.82, song)
        .octave(-1)
        .line(Strings, 0.55, 0, song)
        .octave(0)
        .arp(Piano, 0.46, "E2", 0.5, broken)
        .arp(Harp, 0.42, "G3", 0.5, "0 1 2 3 4 3 2 1")
        .pad(Horn, 0.34, 3, "D3")
        .arp(Strings, 0.52, "E2", 1.0, "0 _ _ _")
        .arp(Bass, 0.55, "E1", 1.0, "0 _ _ 0")
        .line(Celesta, 0.30, 7, "r:1 E6:.5 D6:.5 C#6:2");
    s
}

fn explore() -> Song {
    let verse = "Cmaj7 | % | D | % | Bm7 | % | Em7 | % | Am7 | % | G/B | % | Cadd9 | D | Gadd9 | %";
    let tune = "G5:2 A5:1 | B5:3 | D6:2 B5:1 | A5:3 | F#5:2 G5:1 | A5:2 D6:1 | B5:3 | r:3
        | C6:2 B5:1 | A5:2 E5:1 | D5:2 G5:1 | B5:3 | G5:2 E5:1 | F#5:2 A5:1 | G5:3 | r:3";
    let mut s = Song::new(112.0, 3);

    s.section("Gadd9 | % | Cmaj7/G | % | Gadd9 | % | Cmaj7/G | %")
        .arp(Harp, 0.50, "G2", 0.5, "0 2 3 5 . 4 | 6 . 5 4 . .")
        .pad(Pad, 0.42, 3, "G3")
        .line(Celesta, 0.30, 3, "r:1 D6:1 E6:1 | B5:2 r:1")
        .line(Celesta, 0.30, 7, "r:1 E6:1 D6:1");

    s.section(verse)
        .lead(Flute, 0.68, tune)
        .arp(Harp, 0.40, "G2", 0.5, "0 . 3 4 . . | 0 . 4 5 . 3")
        .arp(Pizzicato, 0.40, "E2", 1.0, "0 . .")
        .pad(Pad, 0.38, 3, "G3")
        .line(Celesta, 0.30, 7, "r:1 G5:1 B5:1 | r:3")
        .line(Celesta, 0.30, 15, "D6:1 B5:1 A5:1");

    s.section("Em7 | % | Cmaj7 | % | Am7 | % | Dsus4 | D")
        .arp(Pizzicato, 0.46, "E2", 0.5, "0 . 2 . 4 5 | . 6 . 5 4 .")
        .line(
            Celesta,
            0.40,
            0,
            "r:1 G5:1 A5:1 | B5:2 r:1 | r:1 G5:1 A5:1 | B5:1 D6:1 r:1 | r:1 C6:1 B5:1 | A5:2 r:1 | r:1 G5:1 A5:1 | F#5:2 r:1",
        )
        .drum(FrameDrum, 0.34, 1.0, "x.o")
        .hairpin(0.5, 1.0)
        .pad(Strings, 0.34, 3, "G3")
        .swell_out(0.30);

    s.section("Ebmaj7 | % | F6 | % | Dm7 | % | Gm7 | % | Ebmaj7 | % | F | % | Gsus4 | % | G | %")
        .hit(Cymbal, 0.26, 0.0)
        .hairpin(0.85, 1.05)
        .lead(
            Violins,
            0.74,
            "Bb4:2 C5:1 | D5:3 | F5:2 D5:1 | C5:3 | A4:2 Bb4:1 | C5:2 F5:1 | D5:3 | r:2 D5:1
            | Eb5:2 F5:1 | G5:3 | A5:2 G5:1 | F5:2 C5:1 | D5:2 C5:1 | D5:3 | B4:2 D5:1 | G5:3",
        )
        .pad(Horn, 0.34, 3, "D3")
        .arp(Harp, 0.46, "G2", 0.5, "0 2 3 4 5 4")
        .arp(Bass, 0.50, "E1", 1.0, "0 _ .")
        .drum(FrameDrum, 0.42, 0.5, "x.o.xo")
        .drum(Shaker, 0.30, 0.5, "o.xo.o")
        .line(Flute, 0.40, 14, "r:1 D6:.5 E6:.5 F#6:.5 A6:.5 | G6:3");

    s.section(verse)
        .lead(Flute, 0.68, tune)
        .line(
            Strings,
            0.36,
            0,
            "E4:3 | G4:3 | F#4:3 | A4:3 | F#4:3 | D4:3 | E4:3 | G4:3
            | E4:3 | C4:3 | D4:3 | G4:3 | E4:3 | F#4:3 | D4:3 | B3:3",
        )
        .arp(Harp, 0.42, "G2", 0.5, "0 2 3 5 4 3 | 0 2 4 6 5 3")
        .arp(Pizzicato, 0.40, "E2", 1.0, "0 . .")
        .pad(Pad, 0.36, 3, "G3")
        .line(Celesta, 0.30, 7, "r:1 G5:1 B5:1 | r:3")
        .drum(FrameDrum, 0.28, 1.0, "x.o");
    s
}

fn temple() -> Song {
    let mut s = Song::new(60.0, 4);

    s.section("Dm9 | % | Bbmaj7/D | %")
        .pad(Pad, 0.44, 4, "A3")
        .arp(Strings, 0.34, "D2", 1.0, "0 _ _ _")
        .line(Bell, 0.46, 0, "D4:4 | r:3 A4:1 | D4:4 | r:4")
        .drum(Rim, 0.26, 0.25, "................|............x..o");

    s.section("Dm7 | Am7 | C | Bbmaj7 | Gm7 | Dm/F | Eb | A7sus4")
        .lead(
            Celesta,
            0.62,
            "D5:1.5 E5:.5 F5:2 | A5:1.5 F5:.5 E5:2 | C5:1.5 D5:.5 E5:2 | F5:1.5 E5:.5 D5:2
            | r:2 G5:1 Bb5:1 | A5:4 | G5:1.5 F5:.5 Eb5:2 | E5:4",
        )
        .line(Bell, 0.38, 0, "r:2 D4:2 | r:4 | r:2 C4:2 | r:4 | G4:4 | r:4 | Eb4:4 | r:4")
        .arp(Harp, 0.32, "D3", 0.5, "0 . . 4 . 5 . .")
        .pad(Pad, 0.42, 4, "A3")
        .arp(Strings, 0.36, "C2", 1.0, "0 _ _ _")
        .drum(Rim, 0.22, 0.25, "............x..o|................");

    s.section("Dm9 | Bbm6 | Dm9 | Bbm6 | Gm9 | Ebmaj7 | Em7b5 | A7b9")
        .lead(
            Flute,
            0.60,
            "A4:2 D5:1 E5:1 | F5:2 Db5:2 | A4:2 D5:1 F5:1 | G5:1.5 F5:.5 Db5:2
            | D5:1.5 F5:.5 A5:2 | G5:3 F5:1 | E5:2 D5:1 Bb4:1 | C#5:2 E5:2",
        )
        .pad(Choir, 0.34, 3, "F3")
        .arp(Strings, 0.38, "C2", 1.0, "0 _ _ _")
        .arp(Harp, 0.30, "D3", 0.5, ". . 2 . 4 . 5 .")
        .drum(Taiko, 0.26, 0.5, "x..o....")
        .line(Bell, 0.34, 0, "D4:4 | r:4 | r:4 | r:4 | G4:4 | r:4 | E4:4 | r:4");

    s.section("Dm7 | Am7 | C | Bbmaj7 | Gm7 | Am7 | Bb | Asus4 A")
        .lead(
            Celesta,
            0.62,
            "D5:1.5 E5:.5 F5:2 | A5:1.5 F5:.5 E5:2 | C5:1.5 D5:.5 E5:2 | F5:1.5 E5:.5 D5:2
            | G5:1.5 A5:.5 Bb5:2 | C6:1.5 Bb5:.5 A5:2 | D6:1.5 C6:.5 Bb5:1 F5:1 | D5:2 C#5:2",
        )
        .line(Flute, 0.42, 0, "r:2 D4:1.5 E4:.5 | E4:2 A4:2 | G4:2 C4:1.5 D4:.5 | D4:2 F4:2")
        .hairpin(0.7, 1.1)
        .pad(Strings, 0.42, 4, "A3")
        .pad(Choir, 0.30, 3, "D3")
        .arp(Strings, 0.42, "C2", 1.0, "0 _ _ _")
        .arp(Harp, 0.36, "D3", 0.5, "0 . 2 . 4 5 4 .")
        .drum(Taiko, 0.30, 0.5, "x..o..o.");

    s.section("Dm9 | % | Dm9 | A7sus4")
        .hairpin(1.0, 0.7)
        .pad(Pad, 0.46, 4, "A3")
        .arp(Strings, 0.34, "A1", 1.0, "0 _ _ _")
        .line(Bell, 0.44, 0, "D4:4 | r:4 | A4:4 | r:4")
        .line(Harp, 0.34, 0, "r:1 D5:.5 E5:.5 A5:2 | r:4 | r:1 D5:.5 E5:.5 F5:2 | r:4")
        .drum(Rim, 0.24, 0.25, "................|........x.....o.");
    s
}

fn combat() -> Song {
    let gallop = "0! . 0 0 2! . 0 0 3! . 0 2 4! . 2 0";
    let mut s = Song::new(150.0, 4);

    s.section("Dm | % | Bb | C")
        .hit(Cymbal, 0.62, 0.0)
        .hairpin(0.9, 1.05)
        .arp(Spiccato, 0.62, "D3", 0.25, gallop)
        .arp(Bass, 0.66, "A1", 0.5, "0! . 0 . 0! . 0 0")
        .drum(Taiko, 0.92, 0.25, "X.....X...X.x...|X.....X...X.x.xx")
        .drum(MidDrum, 0.55, 0.25, "....x.....x...x.")
        .drum(HighDrum, 0.36, 0.25, "x.oox.oox.oox.xx");

    let call = "D5:1.5 E5:.5 F5:2 | A5:1.5 F5:.5 E5:2 | D5:1.5 E5:.5 F5:1 Bb5:1 | G5:1.5 A5:.5 G5:1 E5:1
        | F5:1.5 G5:.5 A5:2 | C6:1.5 A5:.5 G5:2 | Bb5:1.5 A5:.5 G5:1 D5:1 | E5:2 C#5:2
        | D5:1.5 E5:.5 F5:2 | A5:1.5 F5:.5 E5:2 | D5:1.5 E5:.5 F5:1 Bb5:1 | G5:1.5 A5:.5 G5:1 E5:1
        | F5:1.5 D5:.5 F5:1 A5:1 | G5:1.5 E5:.5 G5:1 C6:1 | D6:3 A5:1 | C#6:2 A5:2";
    s.section("Dm | Am7 | Bb | C | Dm | Am7 | Gm7 | A7 | Dm | Am7 | Bb | C | Bbmaj7 | C | Dm | A7")
        .loop_here()
        .octave(-1)
        .lead(Horn, 0.84, call)
        .octave(0)
        .hairpin(0.35, 1.0)
        .line(Violins, 0.70, 0, call)
        .hairpin(0.9, 1.0)
        .pad(Strings, 0.34, 3, "A3")
        .arp(Spiccato, 0.58, "D3", 0.25, gallop)
        .arp(Bass, 0.66, "A1", 0.5, "0! . 0 . 0! . 0 0")
        .drum(Taiko, 0.86, 0.25, "X.....X...X.x...|X.....X...X.x.xx")
        .drum(MidDrum, 0.50, 0.25, "....x.....x...x.|....x.....x..xxx")
        .drum(HighDrum, 0.34, 0.25, "x.oox.oox.oox.xx")
        .drum(Shaker, 0.34, 0.5, "xoxo");

    // The fight holds its breath: strings and drums answer each other...
    s.section("Gm7 | % | Dm | % | Ebmaj7 | % | Dm | %")
        .hit(Cymbal, 0.40, 0.0)
        .lead(
            Violins,
            0.72,
            "G5:.75 F5:.75 D5:.5 G5:1 Bb5:1 | Bb5:.75 A5:.75 G5:.5 D5:2 | F5:.75 E5:.75 D5:.5 F5:1 A5:1 | A5:.75 G5:.75 F5:.5 D5:2
            | G5:.75 F5:.75 Eb5:.5 G5:1 Bb5:1 | D6:.75 C6:.75 Bb5:.5 G5:2 | F5:.75 E5:.75 D5:.5 A5:2 | r:4",
        )
        .line(Horn, 0.72, 7, "r:1 D4:.5 E4:.5 F4:1 A4:1")
        .hairpin(0.8, 1.0)
        .arp(Spiccato, 0.50, "D3", 0.25, "0! . . 0! . . 2 . 3! . 2 . 0 . 0 .")
        .arp(Bass, 0.60, "A1", 0.25, "0! . . 0! . . 0 . 0! . . . 0 . 0 .")
        .drum(Taiko, 0.62, 0.25, "X..x............|..........x.x.xx")
        .drum(MidDrum, 0.40, 0.25, "..........x..x..|..x..x..........")
        .drum(HighDrum, 0.32, 0.25, "x.o.x.o.x.o.x.oo");

    // ...and lunges forward again.
    s.section("Bb | C | A7sus4 | A7")
        .lead(Violins, 0.80, "Bb5:1.5 A5:.5 F5:2 | C6:1.5 Bb5:.5 G5:2 | D6:2 A5:2 | C#6:4")
        .line(Horn, 0.76, 0, "Bb4:2 D4:2 | C5:2 E4:2 | D5:4 | C#5:4")
        .hairpin(0.75, 1.15)
        .pad(Strings, 0.44, 4, "A3")
        .arp(Spiccato, 0.58, "D3", 0.25, gallop)
        .arp(Bass, 0.64, "A1", 0.5, "0! 0 0 0 0! 0 0 0")
        .drum(Taiko, 0.86, 0.25, "X...x...X...x...|X...x...X...x...|X.x.X.x.X.x.X.x.|XxxxXxxxXxxxXxxx")
        .drum(MidDrum, 0.46, 0.25, "..x...x...x...x.")
        .drum(HighDrum, 0.38, 0.25, "xoxoxoxoxoxoxxxx")
        .swell_out(0.62);

    let hope = "F5:1.5 G5:.5 A5:2 | C6:1.5 A5:.5 G5:2 | E5:1.5 F5:.5 G5:1 C6:1 | A5:4
        | F5:1.5 G5:.5 A5:2 | C6:1.5 D6:.5 E6:2 | D6:3 A5:1 | D6:4
        | F5:1.5 G5:.5 A5:2 | C6:1.5 A5:.5 G5:2 | E5:1.5 F5:.5 G5:1 C6:1 | A5:2 D6:2
        | Bb5:1.5 A5:.5 G5:1 D5:1 | Bb5:1.5 C6:.5 D6:2 | E6:2 D6:2 | C#6:4";
    s.section("Bbmaj7 | C | Am7 | Dm | Bbmaj7 | C | Dm | % | Bbmaj7 | C | Am7 | Dm | Gm7 | % | A7sus4 | A7")
        .hit(Cymbal, 0.62, 0.0)
        .hit(Cymbal, 0.45, 32.0)
        .lead(Violins, 0.86, hope)
        .octave(-1)
        .line(Horn, 0.72, 0, hope)
        .octave(0)
        .pad(Choir, 0.42, 4, "A3")
        .arp(Spiccato, 0.56, "D3", 0.25, gallop)
        .arp(Bass, 0.70, "A1", 0.5, "0! . 0 . 0! . 0 0")
        .drum(Taiko, 0.92, 0.25, "X.....X...X.x...|X.....X.x.X.x.xx")
        .drum(MidDrum, 0.52, 0.25, "....x.....x...x.|....x.....x..xxx")
        .drum(HighDrum, 0.36, 0.25, "x.oox.oox.oox.xx")
        .drum(Shaker, 0.36, 0.5, "xoxo");
    s
}

fn boss() -> Song {
    /// One third of a beat: the whole piece marches in triplets.
    const T: f32 = 1.0 / 3.0;
    let march = "0! 0 0 2! 0 0 3! 0 0 2! 1 0";
    let mut s = Song::new(126.0, 4);

    s.section("Cm | % | % | Db/C")
        .hit(Cymbal, 0.70, 0.0)
        .hairpin(0.7, 1.05)
        .pad(Choir, 0.52, 4, "G3")
        .arp(Strings, 0.60, "C2", 1.0, "0 _ _ _")
        .line(Bell, 0.60, 0, "C4:4 | r:4 | C4:4 | r:4")
        .drum(Taiko, 0.95, T, "X..x..X..x.x|X..x..X..xxx")
        .swell_out(0.50);

    let shadow = "C5:1.667 Db5:.333 Eb5:2 | Gb5:1.667 Eb5:.333 Db5:2 | C5:1.667 Db5:.333 Eb5:1 Ab5:1 | G5:1.667 F5:.333 D5:1 B4:1
        | G5:1.667 Ab5:.333 G5:2 | Ab5:1.667 F5:.333 Db5:2 | C6:1.667 Ab5:.333 F5:2 | G5:2 B5:2";
    s.section("Cm | Gb | Ab | G7 | Cm | Db | Fm | G7")
        .loop_here()
        .hit(Cymbal, 0.55, 0.0)
        .octave(-1)
        .lead(Horn, 0.92, shadow)
        .octave(0)
        .pad(Choir, 0.44, 4, "G3")
        .arp(Spiccato, 0.62, "C3", T, march)
        .arp(Bass, 0.72, "G1", 1.0, "0! 0 0! 0")
        .drum(Taiko, 0.95, T, "X.....X..x..|X.....X..x.x")
        .drum(MidDrum, 0.50, T, "...x.....x.x");

    s.section("Cm | Gb | Ab | G7 | Cm | Db | Ab | Bb")
        .hit(Cymbal, 0.45, 0.0)
        .lead(
            Violins,
            0.86,
            "C5:1.667 Db5:.333 Eb5:2 | Gb5:1.667 Eb5:.333 Db5:2 | C5:1.667 Db5:.333 Eb5:1 Ab5:1 | G5:1.667 F5:.333 D5:1 B4:1
            | G5:1.667 Ab5:.333 G5:2 | Ab5:1.667 F5:.333 Db5:2 | C6:1.667 Ab5:.333 Eb5:2 | D5:2 F5:2",
        )
        .octave(-1)
        .line(Horn, 0.72, 0, shadow_without_cadence())
        .octave(0)
        .pad(Choir, 0.46, 4, "G3")
        .arp(Spiccato, 0.62, "C3", T, march)
        .arp(Bass, 0.74, "G1", 1.0, "0! 0 0! 0")
        .drum(Taiko, 0.95, T, "X..x..X..x.x|X.....X..xxx")
        .drum(MidDrum, 0.54, T, "...x.x...x.x")
        .drum(HighDrum, 0.30, T, "x.ox.ox.oxoo")
        .swell_out(0.62);

    let dawn = "Eb5:1.667 F5:.333 G5:2 | Bb5:1.667 G5:.333 F5:2 | D5:1.667 Eb5:.333 F5:1 Bb5:1 | G5:4
        | Eb5:1.667 F5:.333 G5:2 | Bb5:1.667 C6:.333 D6:2 | C6:4 | r:2 G5:1 C6:1
        | Eb5:1.667 F5:.333 G5:2 | Bb5:1.667 G5:.333 F5:2 | D5:1.667 Eb5:.333 F5:1 Bb5:1 | G5:2 Eb5:1 G5:1
        | Ab5:1.667 G5:.333 F5:1 C5:1 | Ab5:1.667 F5:.333 Db5:2 | C5:2 D5:2 | B4:2 D5:1 G5:1";
    s.section("Abmaj7 | Bb | Gm7 | Cm7 | Abmaj7 | Bb | Cm | % | Abmaj7 | Bb | Gm7 | Cm7 | Fm7 | Db | G7sus4 | G7")
        .hit(Cymbal, 0.70, 0.0)
        .hit(Cymbal, 0.50, 32.0)
        .lead(Violins, 0.90, dawn)
        .octave(-1)
        .line(Horn, 0.70, 0, dawn)
        .octave(0)
        .pad(Choir, 0.50, 4, "Ab3")
        .arp(Harp, 0.36, "C3", T, "0 1 2 3 4 5 6 5 4 3 2 1")
        .arp(Spiccato, 0.48, "C3", T, march)
        .arp(Bass, 0.72, "G1", 1.0, "0! . 0 0")
        .drum(Taiko, 0.82, T, "X........x.x|X.....x..x..")
        .drum(MidDrum, 0.42, T, "......x....x");

    let chant = "C5:1 C5:.667 C5:.333 Eb5:1 D5:1 | Db5:2 F5:2 | C5:1 C5:.667 C5:.333 G5:1 F5:1 | Gb5:2 Db5:2
        | C5:1 C5:.667 C5:.333 Eb5:1 D5:1 | Db5:2 Ab5:2 | Ab5:2 C5:1 F5:1 | G5:2 B4:2";
    s.section("Cm | Db | Cm | Gb | Cm | Db | Fm | G7")
        .hairpin(0.85, 1.1)
        .lead(Choir, 0.95, chant)
        .pad(Choir, 0.55, 3, "G3")
        .octave(-1)
        .line(Horn, 0.74, 0, chant)
        .octave(0)
        .line(Bell, 0.62, 0, "C4:4 | r:4 | C4:4 | r:4 | C4:4 | r:4 | F4:4 | G4:4")
        .arp(Strings, 0.54, "C2", 1.0, "0! _ 0 _")
        .arp(Spiccato, 0.60, "C3", T, "0! . 0 0! . . 0! . 0 0! 0 0")
        .drum(Taiko, 0.88, T, "X..X..X.xX.x|X..X..X.xXxx")
        .drum(MidDrum, 0.56, T, "..x..x..x.xx")
        .drum(HighDrum, 0.34, T, "x.ox.ox.ox.o")
        .swell_out(0.65);
    s
}

/// Horn counterpart of the second boss verse, which ends on the way to E flat.
fn shadow_without_cadence() -> &'static str {
    "C5:4 | Db5:4 | C5:2 Eb5:2 | D5:2 B4:2 | Eb5:4 | F5:2 Db5:2 | Eb5:2 C5:2 | Bb4:2 D5:2"
}

fn victory() -> Song {
    let mut s = Song::new(76.0, 4);

    s.section("G | A | Bm7 | Gmaj7 A7")
        .hairpin(0.55, 1.05)
        .line(Horn, 0.78, 0, "B3:2 D4:2 | C#4:2 E4:2 | D4:2 F#4:2 | B4:2 C#5:2")
        .pad(Strings, 0.62, 4, "G3")
        .arp(Strings, 0.55, "E2", 1.0, "0 _ _ _")
        .arp(Harp, 0.55, "G2", 0.25, "0 1 2 3 4 5 6 7 8 9 8 7 6 5 4 3")
        .drum(Taiko, 0.40, 0.5, "o.......|o...o.ox")
        .swell_out(0.62);

    let song = "D5:1.5 E5:.5 F#5:2 | A5:1.5 F#5:.5 E5:2 | C#5:1.5 D5:.5 E5:1 A5:1 | F#5:3 D5:.5 E5:.5
        | G5:1.5 F#5:.5 E5:1 B5:1 | A5:1.5 G5:.5 E5:1 C#5:1 | D5:1 F#5:1 A5:2 | D6:4";
    s.section("Gmaj7 | A7 | F#m7 | Bm7 | Em7 | A7 | D | %")
        .hit(Cymbal, 0.70, 0.0)
        .hit(Cymbal, 0.55, 24.0)
        .lead(Violins, 0.92, song)
        .octave(-1)
        .line(Horn, 0.78, 0, song)
        .octave(0)
        .pad(Choir, 0.42, 4, "A3")
        .arp(Strings, 0.62, "E2", 1.0, "0 _ _ _")
        .arp(Bass, 0.66, "E1", 1.0, "0 _ 0 0")
        .arp(Harp, 0.52, "G3", 0.5, "0 2 3 4 5 4 3 2")
        .arp(Piano, 0.46, "E2", 0.5, "0 2 4 5 6 5 4 2")
        .drum(Taiko, 0.55, 0.5, "X.....o.|X...o.xx")
        .line(Celesta, 0.44, 6, "D6:.5 E6:.5 F#6:.5 A6:.5 D7:2 | r:4");

    s.section("Gmaj7 | A/G | F#m7 | Bm7 | Em7 | A7 | Dadd9 | %")
        .loop_here()
        .lead(
            Flute,
            0.60,
            "D5:1.5 E5:.5 F#5:2 | A5:1.5 F#5:.5 E5:2 | C#5:1.5 D5:.5 E5:1 A5:1 | F#5:3 r:1
            | G5:1.5 F#5:.5 E5:1 B4:1 | E5:1.5 D5:.5 C#5:1 E5:1 | D5:4 | r:4",
        )
        .arp(Piano, 0.42, "E2", 0.5, "0 2 4 5 6 5 4 2")
        .pad(Pad, 0.40, 3, "A3")
        .line(Celesta, 0.34, 7, "r:1 A5:.5 D6:.5 F#6:2");

    s.section("Gmaj7 | F#m7 | Em7 | D | Gmaj7 | A7sus4 | Dadd9 | %")
        .lead(
            Piano,
            0.78,
            "B5:1.5 A5:.5 F#5:2 | A5:2 E5:2 | G5:2 B4:1 D5:1 | F#5:4
            | D5:1.5 E5:.5 F#5:2 | E5:2 D5:1 E5:1 | D5:4 | r:4",
        )
        .pad(Strings, 0.35, 4, "A3")
        .arp(Strings, 0.35, "E2", 1.0, "0 _ _ _")
        .arp(Harp, 0.32, "B2", 0.5, "0 2 4 5 6 5 4 2")
        .line(Celesta, 0.32, 3, "r:1 A5:.5 D6:.5 F#6:2")
        .line(Celesta, 0.32, 7, "r:1 A5:.5 D6:.5 A6:2");
    s
}
