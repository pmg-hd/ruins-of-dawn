//! The music that all levels share. Like every piece of the score it is built on the "Dawn" motif, scale degrees `1. 2 3 - | 5. 3 2 -`:
//!
//! - Title (D major): the motif over IV-V-iii-vi. The phrase never rests on the tonic; it keeps asking.
//! - Boss (C minor): the motif corrupted with a flat second and fifth, answered by the pure one in E flat.
//! - Victory (D major): the title phrase, at last with its full cadence.
//!
//! Each piece is a stack of layers that share its bar lines. The fades say which mood brings a layer in; layers written after `free` loop
//! on their own over a pedal and replace the harmony when the mood turns.
use super::{
    band::Inst::*,
    score::{Layer, Piece},
};
use crate::{
    music::bank::{Axis::*, Rate::*},
    types::Music,
};

pub fn all() -> Vec<Piece> {
    [title(), boss(), victory()].map(Piece::finish).into()
}

/// Broken chord of the title and the ending, shared so that both use the same recordings.
const BROKEN: &str = "0 2 4 5 6 5 4 2";

/// First phrase of the title, which the ending remembers.
const FIRST: &str = "Gmaj7 | A7 | F#m7 | Bm7 | Em7 | F#m7 | Gmaj7 | A7sus4 A7";
const FIRST_TUNE: &str = "D5:1.5 E5:.5 F#5:2 | A5:1.5 F#5:.5 E5:2 | C#5:1.5 D5:.5 E5:1 A5:1 | F#5:3 D5:.5 E5:.5
    | G5:1.5 F#5:.5 E5:1 B4:1 | A5:1.5 E5:.5 C#5:2 | B5:1.5 A5:.5 F#5:1 D5:1 | E5:3 r:1";

fn title() -> Piece {
    let mut s = Piece::new(Music::Title, 72.0, 4, "D");
    s.db = -3.5;
    let bed = s.layer(Layer::new("bed", -7.0).rate(Low).wide(0.8).hall(0.5));
    let piano = s.layer(Layer::new("piano", -5.0).hall(0.35).pan(-0.12));
    let lead = s.layer(Layer::new("lead", 0.0).cell(4).hall(0.40).melody());
    let strings = s.layer(Layer::new("strings", -5.0).cell(4).wide(0.6).hall(0.5));
    let harp = s.layer(Layer::new("harp", -8.0).pan(-0.4).hall(0.45));
    let bells = s.layer(Layer::new("bells", -6.5).cell(4).pan(0.4).hall(0.6));
    let bass = s.layer(Layer::new("bass", -6.0).rate(Low).hall(0.15).pan(0.1));
    let horn = s.layer(Layer::new("horn", -6.0).rate(Low).cell(4).pan(0.3).hall(0.5));
    let air = s.layer(Layer::new("air", -10.0).rate(High).pan(0.15).hall(0.3));

    s.section("intro", "Gmaj7 | A/G | Gmaj7 | A/G");
    s.on(bed).hairpin(0.75, 1.0).pad(Pad, 0.44, 3, "D4");
    s.on(piano).hairpin(0.8, 1.0).arp(Piano, 0.40, "G2", 0.5, BROKEN);
    s.on(bells).line(Celesta, 0.40, 0, "r:2 D6:.75 E6:.25 F#6:1 | E6:2 r:2 | r:2 F#6:.75 E6:.25 D6:1 | E6:2 r:2");

    s.section("first", FIRST);
    s.on(lead).line(Piano, 0.72, 0, FIRST_TUNE);
    s.on(piano).arp(Piano, 0.40, "E2", 0.5, BROKEN);
    s.on(bed).pad(Pad, 0.42, 3, "A3");
    s.on(strings).hairpin(0.6, 1.0).line(Strings, 0.42, 4, "B4:4 | C#5:4 | D5:4 | D5:2 C#5:2");
    s.on(bells).line(Celesta, 0.34, 3, "r:1 B5:.5 D6:.5 F#6:2").line(Celesta, 0.34, 7, "r:1 A5:.5 E6:.5 G6:2");

    s.section("answer", "Bm7 | F#m7 | G | D/F# | Em7 | Bm7 | Cadd9 | A7sus4 A7");
    s.on(lead).line(
        Flute,
        0.70,
        0,
        "F#5:1 A5:1 B5:2 | A5:2 C#6:1.5 B5:.5 | B5:3 A5:.5 G5:.5 | F#5:1 A5:1 D6:2
        | B5:1.5 A5:.5 G5:1 E5:1 | F#5:1.5 G5:.5 A5:1 D5:1 | G5:1 E5:1 D5:1 E5:1 | E5:2 G5:1 A5:1",
    );
    s.on(horn).line(Horn, 0.46, 0, "D4:4 | C#4:4 | D4:2 B3:2 | A3:4 | B3:2 G3:2 | A3:4 | G3:4 | D4:2 C#4:2");
    s.on(harp).arp(Harp, 0.50, "B2", 0.5, "0 2 4 6 7 6 4 2");
    s.on(bass).arp(Bass, 0.55, "E1", 1.0, "0 _ _ .");
    s.on(bed).pad(Pad, 0.38, 3, "A3").pad(Strings, 0.34, 3, "F#3");
    s.on(air).swell_out(0.45);

    s.section("dawn", "Gmaj7 | A7 | F#m7 | Bm7 | Em7 | F#m7 | Gmaj7 Gm6 | A7sus4 A7");
    let song = "D5:1.5 E5:.5 F#5:2 | A5:1.5 F#5:.5 E5:2 | C#5:1.5 D5:.5 E5:1 A5:1 | F#5:3 D5:.5 E5:.5
        | G5:1.5 F#5:.5 E5:1 B4:1 | A5:1.5 E5:.5 C#5:2 | B5:2 Bb5:2 | A5:3 r:1";
    s.on(lead).hairpin(1.05, 0.85).line(Strings, 0.80, 0, song).octave(-1).line(Strings, 0.52, 0, song);
    s.on(horn).line(Horn, 0.42, 0, "B3:4 | C#4:4 | A3:4 | B3:2 A3:2 | G3:4 | A3:4 | D4:2 Bb3:2 | D4:2 C#4:2");
    s.on(piano).arp(Piano, 0.44, "E2", 0.5, BROKEN);
    s.on(harp).arp(Harp, 0.42, "D4", 0.5, "0 2 3 4 5 4 3 2");
    s.on(bed).pad(Pad, 0.38, 3, "A3");
    s.on(bass).arp(Bass, 0.60, "E1", 1.0, "0 _ _ 0");
    s.on(bells).line(Celesta, 0.34, 7, "r:1 E6:.5 D6:.5 C#6:2");
    s.on(air).hit(Cymbal, 0.40, 0.0);
    s
}

fn boss() -> Piece {
    /// One third of a beat: the whole piece marches in triplets.
    const T: f32 = 1.0 / 3.0;
    let march = "0! 0 0 2! 0 0 3! 0 0 2! 1 0";
    let mut s = Piece::new(Music::Boss, 126.0, 4, "Cm");
    s.db = -2.5;
    s.loops = vec![(0, 16), (16, 32), (32, 48)];
    let ostinato = s.layer(Layer::new("ostinato", -5.0).pan(-0.2).hall(0.3));
    let bass = s.layer(Layer::new("bass", -5.0).rate(Low).hall(0.15));
    let taiko = s.layer(Layer::new("taiko", -2.0).hall(0.3));
    let mids = s.layer(Layer::new("mids", -6.0).pan(-0.1).hall(0.3).fade(Wounded, 1.3, 0.6));
    let highs = s.layer(Layer::new("highs", -10.0).rate(High).pan(0.3).hall(0.2).fade(Wounded, 1.2, 0.5));
    let air = s.layer(Layer::new("air", -7.0).rate(High).pan(0.1).hall(0.35));
    let brass = s.layer(Layer::new("brass", 0.0).cell(2).pan(0.2).hall(0.4).fade(Wounded, 1.3, 0.5));
    let strings = s.layer(Layer::new("strings", -1.0).cell(2).pan(-0.2).wide(0.5).hall(0.4).fade(Wounded, 1.2, 0.5).melody());
    let choir = s.layer(Layer::new("choir", -2.0).rate(Low).wide(0.8).hall(0.6));
    let bells = s.layer(Layer::new("bells", -7.0).pan(0.2).hall(0.7));
    let harp = s.layer(Layer::new("harp", -9.0).pan(-0.4).hall(0.4));

    // First phase: the corrupted motif, twice.
    let shadow = "C5:1.667 Db5:.333 Eb5:2 | Gb5:1.667 Eb5:.333 Db5:2 | C5:1.667 Db5:.333 Eb5:1 Ab5:1 | G5:1.667 F5:.333 D5:1 B4:1
        | G5:1.667 Ab5:.333 G5:2 | Ab5:1.667 F5:.333 Db5:2 | C6:1.667 Ab5:.333 F5:2 | G5:2 B5:2";
    s.section("shadow", "Cm | Gb | Abmaj7 | G7 | Cm | Db | Fm | G7 | Cm | Gb | Abmaj7 | G7 | Cm | Db | Abmaj7 | G7");
    s.on(air).hit(Cymbal, 0.60, 0.0).hit(Gong, 0.55, 0.0).hit(Cymbal, 0.45, 32.0).swell_out(0.6);
    s.on(brass).octave(-1).line(Horn, 0.92, 0, shadow);
    s.on(brass).octave(-1).line(Horn, 0.76, 8, "C5:4 | Db5:4 | C5:2 Eb5:2 | D5:2 B4:2 | Eb5:4 | F5:2 Db5:2 | Eb5:2 C5:2 | D5:2 B4:2");
    s.on(strings).line(
        Strings,
        0.84,
        8,
        "C5:1.667 Db5:.333 Eb5:2 | Gb5:1.667 Eb5:.333 Db5:2 | C5:1.667 Db5:.333 Eb5:1 Ab5:1 | G5:1.667 F5:.333 D5:1 B4:1
        | G5:1.667 Ab5:.333 G5:2 | Ab5:1.667 F5:.333 Db5:2 | C6:1.667 Ab5:.333 Eb5:2 | D5:2 G5:2",
    );
    s.on(choir).pad(Choir, 0.46, 4, "G3");
    s.on(ostinato).arp(Spiccato, 0.66, "C3", T, march);
    s.on(bass).arp(Bass, 0.74, "G1", 1.0, "0! 0 0! 0");
    s.on(taiko).drum(Taiko, 0.95, T, "X.....X..x..|X.....X..x.x");
    s.on(mids).drum(MidDrum, 0.56, T, "...x.....x.x");
    s.on(bells).line(Bell, 0.52, 0, "C4:4 | r:4 | r:4 | r:4 | C4:4 | r:4 | r:4 | G3:4");

    // Second phase: a chant around a semitone, as the cores glow.
    s.section("chant", "Cm | Db | Cm | Gb | Cm | Db | Fm | G7 | Cm | Db/C | Cm | Db/C | Abmaj7 | Fm | Dm7b5 | G7b9");
    s.on(choir).hairpin(0.85, 1.1).pad(Choir, 0.40, 3, "C3").line(
        Choir,
        0.90,
        0,
        "C5:1 C5:.667 C5:.333 Eb5:1 D5:1 | Db5:2 F5:2 | C5:1 C5:.667 C5:.333 G5:1 F5:1 | Gb5:2 Db5:2
        | C5:1 C5:.667 C5:.333 Eb5:1 D5:1 | Db5:2 Ab5:2 | Ab5:2 C5:1 F5:1 | G5:2 B4:2",
    );
    s.on(strings).line(
        Strings,
        0.80,
        8,
        "G5:.667 G5:.333 G5:1 Ab5:1 G5:1 | F5:2 Db5:2 | G5:.667 G5:.333 G5:1 Ab5:1 C6:1 | Ab5:2 F5:2
        | C6:1.667 Bb5:.333 G5:2 | Ab5:1.667 G5:.333 F5:2 | F5:1.667 Eb5:.333 D5:2 | Ab5:2 G5:2",
    );
    s.on(brass).line(Brass, 0.74, 0, "C3+G3:3 r:1 | Db3+Ab3:3 r:1 | C3+G3:3 r:1 | Gb2+Db3:3 r:1 | C3+G3:3 r:1 | Db3+Ab3:3 r:1 | F3+C4:2 F3+Ab3:2 | G2+D3:2 G3+B3:2");
    s.on(brass).line(Brass, 0.78, 8, "C3+G3+Eb4:.667 C3:.333 C3+G3+Eb4:1 r:2 | Db3+Ab3+F4:2 r:2 | C3+G3+Eb4:.667 C3:.333 C3+G3+Eb4:1 r:2 | Db3+Ab3+F4:2 r:2 | Ab2+Eb3+C4:3 r:1 | F2+C3+Ab3:3 r:1 | D3+Ab3+C4:2 F4:2 | G2+F3+B3:4");
    s.on(bells).line(Bell, 0.58, 0, "C4:4 | r:4 | C4:4 | r:4 | C4:4 | r:4 | F4:4 | G4:4 | C4:4 | r:4 | C4:4 | r:4 | Ab3:4 | r:4 | D4:4 | G3:4");
    s.on(ostinato).arp(Spiccato, 0.62, "C3", T, "0! . 0 0! . . 0! . 0 0! 0 0");
    s.on(bass).arp(Bass, 0.76, "G1", T, "0! . . 0 . 0 0! . . 0 . .");
    s.on(taiko).drum(Taiko, 1.0, T, "X..X..X.xX.x|X..X..X.xXxx");
    s.on(mids).drum(MidDrum, 0.62, T, "..x..x..x.xx");
    s.on(highs).drum(HighDrum, 0.42, T, "x.ox.ox.ox.o");
    s.on(air).hit(Cymbal, 0.55, 0.0).hit(Gong, 0.45, 32.0).swell_out(0.65);

    // Last phase: the pure motif in E flat fights back over the full march.
    let dawn = "Eb5:1.667 F5:.333 G5:2 | Bb5:1.667 G5:.333 F5:2 | D5:1.667 Eb5:.333 F5:1 Bb5:1 | G5:4
        | Eb5:1.667 F5:.333 G5:2 | Bb5:1.667 C6:.333 D6:2 | C6:4 | r:2 G5:1 C6:1
        | Eb5:1.667 F5:.333 G5:2 | Bb5:1.667 G5:.333 F5:2 | D5:1.667 Eb5:.333 F5:1 Bb5:1 | G5:2 Eb5:1 G5:1
        | Ab5:1.667 G5:.333 F5:1 C5:1 | Ab5:1.667 F5:.333 Db5:2 | C5:2 D5:2 | B4:2 D5:1 G5:1";
    s.section("dawn", "Abmaj7 | Bb | Gm7 | Cm7 | Abmaj7 | Bb | Cm | % | Abmaj7 | Bb | Gm7 | Cm7 | Fm7 | Db | G7sus4 | G7");
    s.on(air).hit(Cymbal, 0.70, 0.0).hit(Cymbal, 0.55, 32.0).swell_out(0.65);
    s.on(strings).line(Strings, 0.90, 0, dawn);
    s.on(brass).octave(-1).line(Brass, 0.84, 0, dawn);
    s.on(choir).pad(Choir, 0.54, 4, "Ab3");
    s.on(harp).arp(Harp, 0.54, "C3", T, "0 1 2 3 4 5 6 5 4 3 2 1");
    s.on(ostinato).arp(Spiccato, 0.62, "C3", T, march);
    s.on(bass).arp(Bass, 0.76, "G1", 1.0, "0! . 0 0");
    s.on(taiko).drum(Taiko, 0.95, T, "X..x..X..x.x|X.....X..xxx");
    s.on(mids).drum(MidDrum, 0.58, T, "...x.x...x.x");
    s.on(highs).drum(HighDrum, 0.40, T, "x.ox.ox.oxoo");

    s.free("C5 | %");
    let heart = s.layer(Layer::new("heart", -6.0).rate(Low).hall(0.1).fade(Wounded, 0.35, 0.70));
    s.on(heart).drum(Heart, 0.9, T, "X.x.........");
    s
}

fn victory() -> Piece {
    let mut s = Piece::new(Music::Victory, 72.0, 4, "D");
    s.db = -2.5;
    s.loops = vec![(12, 28)];
    let bed = s.layer(Layer::new("bed", -6.0).rate(Low).wide(0.8).hall(0.5));
    let piano = s.layer(Layer::new("piano", -6.0).pan(-0.12).hall(0.35));
    let lead = s.layer(Layer::new("lead", 0.0).cell(4).wide(0.3).hall(0.45).melody());
    let horn = s.layer(Layer::new("horn", -3.0).cell(4).pan(0.25).hall(0.5));
    let strings = s.layer(Layer::new("strings", -6.0).wide(0.7).hall(0.5));
    let choir = s.layer(Layer::new("choir", -6.0).rate(Low).wide(0.8).hall(0.6));
    let harp = s.layer(Layer::new("harp", -8.0).pan(-0.4).hall(0.45));
    let bells = s.layer(Layer::new("bells", -9.0).cell(4).pan(0.4).hall(0.6));
    let bass = s.layer(Layer::new("bass", -6.0).rate(Low).pan(0.1).hall(0.15));
    let skins = s.layer(Layer::new("skins", -5.0).hall(0.4));
    let air = s.layer(Layer::new("air", -8.0).rate(High).pan(0.15).hall(0.35));

    s.section("ascent", "G | A | Bm7 | Gmaj7 A7");
    s.on(horn).hairpin(0.6, 1.05).line(Horn, 0.80, 0, "B3:2 D4:2 | C#4:2 E4:2 | D4:2 F#4:2 | B4:2 C#5:2");
    s.on(strings).hairpin(0.6, 1.05).pad(Strings, 0.60, 4, "G3");
    s.on(bed).arp(Strings, 0.55, "E2", 4.0, "0");
    s.on(harp).arp(Harp, 0.56, "G2", 0.25, "0 1 2 3 4 5 6 7 8 9 8 7 6 5 4 3");
    s.on(skins).drum(Taiko, 0.44, 0.5, "o.......|x...o.ox");
    s.on(air).swell_out(0.62);

    let song = "D5:1.5 E5:.5 F#5:2 | A5:1.5 F#5:.5 E5:2 | C#5:1.5 D5:.5 E5:1 A5:1 | F#5:3 D5:.5 E5:.5
        | G5:1.5 F#5:.5 E5:1 B5:1 | A5:1.5 G5:.5 E5:1 C#5:1 | D5:1 F#5:1 A5:2 | D6:4";
    s.section("dawn", "Gmaj7 | A7 | F#m7 | Bm7 | Em7 | A7 | D | %");
    s.on(air).hit(Cymbal, 0.66, 0.0).hit(Cymbal, 0.55, 24.0);
    s.on(lead).line(Strings, 0.90, 0, song);
    s.on(horn).octave(-1).line(Horn, 0.80, 0, song);
    s.on(choir).pad(Choir, 0.48, 4, "A3");
    s.on(bed).arp(Strings, 0.55, "E2", 4.0, "0").pad(Pad, 0.38, 3, "A3");
    s.on(bass).arp(Bass, 0.66, "E1", 1.0, "0 _ 0 0");
    s.on(harp).arp(Harp, 0.54, "G3", 0.5, "0 2 3 4 5 4 3 2");
    s.on(piano).arp(Piano, 0.44, "E2", 0.5, BROKEN);
    s.on(skins).drum(Taiko, 0.60, 0.5, "X.....o.|X...o.xx");
    s.on(bells).line(Celesta, 0.48, 6, "D6:.5 E6:.5 F#6:.5 A6:.5 D7:2 | r:4");

    // The title again, note for note, but this time the phrase comes home.
    s.section("memory", FIRST);
    s.on(lead).line(Piano, 0.72, 0, FIRST_TUNE);
    s.on(piano).arp(Piano, 0.40, "E2", 0.5, BROKEN);
    s.on(bed).pad(Pad, 0.42, 3, "A3");
    s.on(bells).line(Celesta, 0.34, 3, "r:1 B5:.5 D6:.5 F#6:2").line(Celesta, 0.34, 7, "r:1 A5:.5 E6:.5 G6:2");

    s.section("home", "Gmaj7 | A7 | F#m7 | Bm7 | Em7 | A7 | Dadd9 | %");
    s.on(lead).line(
        Flute,
        0.66,
        0,
        "D5:1.5 E5:.5 F#5:2 | A5:1.5 F#5:.5 E5:2 | C#5:1.5 D5:.5 E5:1 A5:1 | F#5:3 r:1
        | G5:1.5 F#5:.5 E5:1 B4:1 | E5:1.5 D5:.5 C#5:1 E5:1 | D5:4 | r:4",
    );
    s.on(piano).arp(Piano, 0.40, "E2", 0.5, BROKEN);
    s.on(bed).pad(Pad, 0.42, 3, "A3").arp(Strings, 0.40, "E2", 4.0, "0");
    s.on(bells).line(Celesta, 0.36, 7, "r:1 A5:.5 D6:.5 A6:2");
    s
}
