//! Original score. Every piece is built on the "Dawn" motif, scale degrees `1. 2 3 - | 5. 3 2 -`:
//!
//! - Title (D major): the motif over IV-V-iii-vi. The phrase never rests on the tonic; it keeps asking.
//! - Explore (G major, 3/4): the motif at half speed, with a detour through B flat in the strings.
//! - Temple (D dorian): the motif in minor, on bells, over chords that never quite settle.
//! - Combat (D minor): the motif as a horn call; its major form breaks through in the last section.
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
    [title(), explore(), temple(), combat(), boss(), victory()].map(Piece::finish).into()
}

/// Broken chord of the title and the ending, shared so that both use the same recordings.
const BROKEN: &str = "0 2 4 5 6 5 4 2";

/// First phrase of the title, which the ending remembers.
const FIRST: &str = "Gmaj7 | A7 | F#m7 | Bm7 | Em7 | F#m7 | Gmaj7 | A7sus4 A7";
const FIRST_TUNE: &str = "D5:1.5 E5:.5 F#5:2 | A5:1.5 F#5:.5 E5:2 | C#5:1.5 D5:.5 E5:1 A5:1 | F#5:3 D5:.5 E5:.5
    | G5:1.5 F#5:.5 E5:1 B4:1 | A5:1.5 E5:.5 C#5:2 | B5:1.5 A5:.5 F#5:1 D5:1 | E5:3 r:1";

fn title() -> Piece {
    let mut s = Piece::new(Music::Title, 72.0, 4);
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

fn explore() -> Piece {
    let verse = "Cmaj7 | % | D | % | Bm7 | % | Em7 | % | Am7 | % | G/B | % | Cadd9 | D | Gadd9 | %";
    let tune = "G5:2 A5:1 | B5:3 | D6:2 B5:1 | A5:3 | F#5:2 G5:1 | A5:2 D6:1 | B5:3 | r:3
        | C6:2 B5:1 | A5:2 E5:1 | D5:2 G5:1 | B5:3 | G5:2 E5:1 | F#5:2 A5:1 | G5:3 | r:3";
    let lift = "Bb4:2 C5:1 | D5:3 | F5:2 D5:1 | C5:3 | A4:2 Bb4:1 | C5:2 F5:1 | D5:3 | r:2 D5:1
        | Eb5:2 F5:1 | G5:3 | A5:2 G5:1 | F5:2 C5:1 | D5:2 C5:1 | D5:3 | B4:2 D5:1 | G5:3";
    let mut s = Piece::new(Music::Explore, 112.0, 3);
    s.db = -2.0;
    s.entries = vec![0, 24];
    let calm = |l: Layer| l.fade(Danger, 0.30, 0.10).fade(Wounded, 0.60, 0.35);
    let bed = s.layer(calm(Layer::new("bed", -6.0).rate(Low).cell(2).wide(0.8).hall(0.5)).fade(Peril, 1.5, 0.2));
    let harp = s.layer(calm(Layer::new("harp", -5.0).pan(-0.4).hall(0.42)).fade(Motion, 0.05, 0.40).fade(Peril, 0.7, 0.3));
    let solo = s.layer(calm(Layer::new("solo", -1.0).cell(4).pan(-0.1).hall(0.5)).fade(Motion, 0.50, 0.20).fade(Peril, 0.7, 0.3).pass(0, 2).melody());
    let lead = s.layer(calm(Layer::new("tune", 0.0).cell(4).pan(0.12).hall(0.45)).fade(Motion, 0.20, 0.50).fade(Peril, 0.7, 0.3).pass(0, 2).melody());
    s.also(lead, |l| calm(l).fade(Peril, 0.7, 0.3).pass(1, 2));
    let arc = s.layer(calm(Layer::new("strings", 0.0).cell(4).pan(-0.15).wide(0.5).hall(0.5)).fade(Motion, 0.25, 0.55).fade(Peril, 0.7, 0.3).melody());
    let counter = s.layer(calm(Layer::new("counter", -6.0).rate(Low).cell(4).pan(-0.2).wide(0.5).hall(0.5)).fade(Motion, 0.25, 0.55).fade(Peril, 0.7, 0.3));
    let inner = s.layer(calm(Layer::new("inner", -6.0).rate(Low).cell(4).pan(0.3).hall(0.5)).fade(Motion, 0.35, 0.65).fade(Peril, 0.7, 0.3));
    let bells = s.layer(calm(Layer::new("bells", -7.0).cell(4).pan(0.4).hall(0.6)));
    let pulse = s.layer(calm(Layer::new("pulse", -8.0).pan(0.2).hall(0.25)).fade(Motion, 0.15, 0.50));
    let skins = s.layer(calm(Layer::new("skins", -8.0).hall(0.25)).fade(Motion, 0.35, 0.70).fade(Peril, 0.6, 0.2));
    let dust = s.layer(calm(Layer::new("dust", -14.0).rate(High).pan(0.35).hall(0.15)).fade(Motion, 0.55, 0.90).fade(Peril, 0.6, 0.2));
    let run = s.layer(calm(Layer::new("run", -8.0).pan(-0.2).hall(0.3)).fade(Motion, 0.70, 1.0).fade(Peril, 0.6, 0.2));

    s.section("open", "Gadd9 | % | Cmaj7/G | % | Gadd9 | % | Cmaj7/G | %");
    s.on(bed).pad(Pad, 0.44, 3, "G3").arp(Strings, 0.30, "G2", 3.0, "0");
    s.on(harp).arp(Harp, 0.52, "G2", 0.5, "0 2 3 5 . 4 | 6 . 5 4 . .");
    s.on(solo).line(Piano, 0.50, 0, "r:1 D5:2 | G4+B4:3 | r:1 E5:1 G5:1 | B4+D5:3 | r:1 D5:1 A5:1 | G5:3 | r:1 E5:1 D5:1 | B4:3");
    s.on(bells).line(Celesta, 0.36, 3, "r:1 D6:1 E6:1 | B5:2 r:1").line(Celesta, 0.36, 7, "r:1 E6:1 D6:1");
    s.on(pulse).arp(Pizzicato, 0.40, "E2", 1.0, "0 . .");

    s.section("verse", verse);
    s.on(bed).pad(Pad, 0.42, 3, "G3").arp(Strings, 0.32, "E2", 3.0, "0");
    s.on(lead).line(Flute, 0.72, 0, tune);
    s.on(solo).line(Piano, 0.60, 0, tune).arp(Piano, 0.30, "G2", 1.0, "0 2 . | . 3 .");
    s.on(harp).arp(Harp, 0.44, "G2", 0.5, "0 . 3 4 . . | 0 . 4 5 . 3");
    s.on(pulse).arp(Pizzicato, 0.44, "E2", 1.0, "0 . 2");
    s.on(skins).drum(FrameDrum, 0.46, 0.5, "x...t.|x..o.t");
    s.on(bells).line(Celesta, 0.36, 7, "r:1 G5:1 B5:1 | r:3").line(Celesta, 0.36, 15, "D6:1 B5:1 A5:1");
    s.on(dust).drum(Shaker, 0.36, 0.5, "o.xo.o");
    s.on(run).arp(Spiccato, 0.40, "D3", 0.5, "0 2 1 3 2 1").drum(Taiko, 0.34, 1.0, "x..|x.o");

    s.section("breath", "Em7 | % | Cmaj7 | % | Am7 | % | Dsus4 | D");
    s.on(bed).pad(Pad, 0.42, 3, "G3").arp(Strings, 0.32, "E2", 3.0, "0");
    s.on(pulse).arp(Pizzicato, 0.46, "E2", 0.5, "0 . 2 . 4 5 | . 6 . 5 4 .");
    s.on(solo).line(Piano, 0.48, 0, "r:1 B4:1 D5:1 | G5:3 | r:1 E5:1 G5:1 | B5:3 | r:1 A5:1 G5:1 | E5:3 | r:1 D5:1 G5:1 | F#5:3");
    s.on(bells).line(
        Celesta,
        0.42,
        0,
        "r:1 G5:1 A5:1 | B5:2 r:1 | r:1 G5:1 A5:1 | B5:1 D6:1 r:1 | r:1 C6:1 B5:1 | A5:2 r:1 | r:1 G5:1 A5:1 | F#5:2 r:1",
    );
    s.on(counter).hairpin(0.5, 1.0).line(Strings, 0.44, 0, "G4:3 | B4:3 | E4:3 | G4:3 | C5:3 | E5:3 | D5:3 | F#5:3");
    s.on(skins).drum(FrameDrum, 0.42, 1.0, "x.t");
    s.on(dust).drum(Shaker, 0.30, 0.5, "o.o.o.").swell_out(0.34);

    s.section("lift", "Ebmaj7 | % | F6 | % | Dm7 | % | Gm7 | % | Ebmaj7 | % | F | % | Gsus4 | % | G | %");
    s.on(arc).hairpin(0.85, 1.05).line(Strings, 0.78, 0, lift);
    s.on(solo).line(Piano, 0.58, 0, lift).arp(Piano, 0.30, "G2", 1.0, "0 2 . | . 3 .");
    s.on(bed).pad(Pad, 0.40, 3, "G3").arp(Strings, 0.34, "D2", 3.0, "0");
    s.on(inner).line(
        Horn,
        0.46,
        0,
        "G3:3 | Bb3:3 | A3:3 | C4:3 | F3:3 | A3:3 | Bb3:3 | D4:3 | G3:3 | Bb3:3 | C4:3 | A3:3 | C4:3 | D4:3 | B3:3 | D4:3",
    );
    s.on(harp).arp(Harp, 0.48, "G2", 0.5, "0 2 3 4 5 4");
    s.on(pulse).arp(Bass, 0.52, "E1", 1.0, "0 _ .").arp(Pizzicato, 0.38, "D3", 1.0, ". 1 2");
    s.on(skins).drum(FrameDrum, 0.50, 0.5, "x.o.to|x.oxt.");
    s.on(dust).hit(Cymbal, 0.30, 0.0).drum(Shaker, 0.36, 0.5, "o.xo.o");
    s.on(run).arp(Spiccato, 0.42, "D3", 0.5, "0! 2 1 3 2 1").drum(Taiko, 0.40, 1.0, "x..|x.o");
    s.on(lead).line(Flute, 0.50, 14, "r:1 D6:.5 E6:.5 F#6:.5 A6:.5 | G6:3");

    s.section("return", verse);
    s.on(bed).pad(Pad, 0.42, 3, "G3").arp(Strings, 0.32, "E2", 3.0, "0");
    s.on(lead).line(
        Flute,
        0.74,
        0,
        "G5:1.5 F#5:.5 A5:1 | B5:2 A5:.5 B5:.5 | D6:1.5 C6:.5 B5:1 | A5:3 | F#5:1.5 E5:.5 G5:1 | A5:1 B5:1 D6:1 | E6:2 D6:1 | B5:3
        | C6:1.5 D6:.5 B5:1 | A5:2 G5:.5 E5:.5 | D5:1 G5:1 A5:1 | B5:2 D6:1 | E6:2 D6:.5 B5:.5 | A5:2 F#5:1 | G5:3 | r:3",
    );
    s.on(solo).line(Piano, 0.46, 0, "r:3 | E5:1 G5:1 B5:1 | r:3 | D5:1 F#5:1 A5:1 | r:3 | D5:1 F#5:1 A5:1 | r:3 | B4:1 E5:1 G5:1 | r:3 | C5:1 E5:1 A5:1 | r:3 | B4:1 D5:1 G5:1 | E5:3 | F#5:3 | B4+D5+G5:3 | r:3");
    s.on(counter).line(
        Strings,
        0.46,
        0,
        "E4:3 | G4:3 | F#4:3 | A4:3 | F#4:3 | D4:3 | E4:3 | G4:3
        | E4:3 | C4:3 | D4:3 | G4:3 | E4:3 | F#4:3 | D4:3 | B3:3",
    );
    s.on(harp).arp(Harp, 0.44, "G2", 0.5, "0 . 3 4 . . | 0 . 4 5 . 3");
    s.on(pulse).arp(Pizzicato, 0.44, "E2", 1.0, "0 . 2");
    s.on(skins).drum(FrameDrum, 0.46, 0.5, "x...t.|x..o.t");
    s.on(dust).drum(Shaker, 0.36, 0.5, "o.xo.o");
    s.on(run).arp(Spiccato, 0.40, "D3", 0.5, "0 2 1 3 2 1").drum(Taiko, 0.34, 1.0, "x..|x.o");
    s.on(bells).line(Celesta, 0.36, 7, "r:1 G5:1 B5:1 | r:3");

    // A drop below the feet: nervous strings and a slow heart over the thinned bed.
    s.free("D5 | % | % | %");
    let edge = s.layer(Layer::new("edge", -5.0).cell(4).wide(0.6).hall(0.5).fade(Peril, 0.15, 0.60).fade(Danger, 0.7, 0.4));
    s.on(edge).line(Tremolo, 0.50, 0, "A5+D6:3 | A5+D6:3 | G5+D6:3 | A5+D6:3");
    let heart = s.layer(Layer::new("heart", -6.0).rate(Low).hall(0.1).fade(Peril, 0.35, 0.80));
    s.on(heart).drum(Heart, 0.80, 0.5, "X.x...");
    s.also(heart, |l| l.fade(Wounded, 0.35, 0.70));

    // Somebody is looking for her.
    s.free("Dm | % | % | %");
    let hunted = s.layer(Layer::new("hunted", -2.0).cell(2).hall(0.3).fade(Danger, 0.10, 0.30));
    s.on(hunted).line(
        Spiccato,
        0.56,
        0,
        "D3:.5 D3 D3 F3 D3 C3 | D3:.5 D3 D3 F3 E3 C3 | D3:.5 D3 D3 F3 D3 C3 | D3:.5 D3 D3 A3 F3 E3",
    );
    let drone = s.layer(Layer::new("drone", -5.0).rate(Low).cell(4).wide(0.4).hall(0.4).fade(Danger, 0.10, 0.30));
    s.on(drone).line(Strings, 0.50, 0, "D2+A2:12").drum(Taiko, 0.36, 1.0, "x..|..o");
    let chase = s.layer(Layer::new("chase", -1.0).cell(2).hall(0.3).fade(Danger, 0.35, 0.60));
    s.on(chase).drum(MidDrum, 0.50, 0.5, "x..x.o|x.ox.x").drum(HighDrum, 0.40, 0.5, ".oo.ox|.oo.xx").drum(Taiko, 0.60, 1.0, "X..");
    s.on(chase).line(Horn, 0.60, 0, "A3:3 | Bb3:3 | A3:3 | C4:1.5 Bb3:1.5");

    wonder(&mut s, "D5 | % | % | % | % | % | % | %", "D5:1 A5 D6 | G6:1 r D6 | r:1 A5 D6 | A6:1 r G6 | r:1 D6 A5 | G5:1 D6 r | A5:1 D6 G6 | D7:1 r:2", 12.0);
    s.free("Gm | % | Ebmaj7/G | % | Cm6/G | % | Dsus4 | D");
    let ache = s.layer(Layer::new("ache", -3.0).rate(Low).cell(4).wide(0.4).hall(0.5).fade(Wounded, 0.35, 0.60).fade(Danger, 0.30, 0.10));
    s.on(ache).pad(Pad, 0.44, 3, "D3").arp(Strings, 0.36, "G2", 3.0, "0");
    s.on(ache).line(Strings, 0.62, 0, "r:1 G3:1 A3:1 | Bb3:3 | r:1 D4:1 Bb3:1 | A3:2 G3:1 | r:1 G3:1 A3:1 | C4:2 Bb3:1 | A3:2 G3:1 | F#3:3");
    s
}

/// Bells on D, G and A, and voices on an open fifth: they fit nearly every chord of the calm pieces.
fn wonder(s: &mut Piece, chords: &str, bells: &str, hold: f32) {
    s.free(chords);
    let glow = s.layer(Layer::new("glow", -9.0).cell(4).wide(0.3).pan(0.2).hall(0.7).fade(Wonder, 0.10, 0.50));
    s.on(glow).line(Chime, 0.46, 0, bells).octave(-1).line(Harp, 0.36, 0, bells);
    let voices = s.layer(Layer::new("voices", -8.0).rate(Low).cell(4).wide(0.8).hall(0.6).fade(Wonder, 0.20, 0.70));
    let bars = (hold / s.meter as f32) as u32;
    s.on(voices).line(Choir, 0.36, 0, &format!("D4+A4+D5:{hold}")).line(Choir, 0.36, bars, &format!("D4+A4+D5+A5:{hold}"));
}

fn temple() -> Piece {
    let mut s = Piece::new(Music::Temple, 60.0, 4);
    s.db = -4.0;
    let calm = |l: Layer| l.fade(Danger, 0.30, 0.10).fade(Wounded, 0.60, 0.35);
    let bed = s.layer(calm(Layer::new("bed", -5.0).rate(Low).wide(0.6).hall(0.6)).fade(Peril, 1.5, 0.2));
    let bowls = s.layer(calm(Layer::new("bowls", -6.0).pan(0.25).hall(0.7)));
    let solo = s.layer(calm(Layer::new("solo", 0.0).cell(4).pan(0.2).hall(0.65)).fade(Peril, 0.8, 0.4).melody());
    let flute = s.layer(calm(Layer::new("flute", -1.0).cell(4).pan(-0.15).hall(0.6)).fade(Peril, 0.8, 0.4));
    let harp = s.layer(calm(Layer::new("harp", -7.0).pan(-0.4).hall(0.55)).fade(Motion, 0.10, 0.45).fade(Peril, 0.8, 0.4));
    let pulse = s.layer(calm(Layer::new("pulse", -6.0).rate(Low).pan(0.15).hall(0.35)).fade(Motion, 0.30, 0.65));
    let skins = s.layer(calm(Layer::new("skins", -6.0).hall(0.5)).fade(Motion, 0.45, 0.80).fade(Peril, 0.7, 0.3));
    let choir = s.layer(calm(Layer::new("choir", -6.0).rate(Low).wide(0.6).hall(0.7)).fade(Motion, 0.20, 0.60));
    s.also(choir, |l| calm(l).fade(Motion, 0.60, 0.20).fade(Wonder, 0.10, 0.50));
    let strings = s.layer(calm(Layer::new("strings", -5.0).wide(0.5).hall(0.55)).fade(Motion, 0.45, 0.80));

    s.section("open", "Dm9 | % | Bbmaj7/D | %");
    s.on(bed).pad(Pad, 0.46, 4, "A3").arp(Strings, 0.34, "D2", 4.0, "0");
    s.on(bowls).line(Bell, 0.50, 0, "D4:4 | r:3 A4:1 | D4:4 | r:4");
    s.on(skins).drum(Rim, 0.34, 0.25, "................|............x..o");
    s.on(pulse).arp(Bass, 0.44, "D2", 0.5, "0 . . . . . 2 .");

    s.section("murals", "Dm9 | Am7 | C | Bbmaj7 | Gm7 | Dm/F | Ebmaj7 | A7sus4");
    s.on(solo).line(
        Celesta,
        0.70,
        0,
        "D5:1.5 E5:.5 F5:2 | A5:1.5 F5:.5 E5:2 | C5:1.5 D5:.5 E5:2 | F5:1.5 E5:.5 D5:2
        | r:2 G5:1 Bb5:1 | A5:4 | G5:1.5 F5:.5 Eb5:2 | E5:4",
    );
    s.on(bowls).line(Bell, 0.42, 0, "r:2 D4:2 | r:4 | r:2 C4:2 | r:4 | G4:4 | r:4 | Eb4:4 | r:4");
    s.on(harp).arp(Harp, 0.40, "D3", 0.5, "0 . . 4 . 5 . .");
    s.on(bed).pad(Pad, 0.44, 4, "A3").arp(Strings, 0.36, "C2", 4.0, "0");
    s.on(skins).drum(Rim, 0.30, 0.25, "............x..o|................").drum(FrameDrum, 0.40, 0.5, "x.....o.");
    s.on(pulse).arp(Bass, 0.46, "C2", 0.5, "0 . . 0 . . 2 .");

    s.section("dark", "Dm9 | Ebmaj7 | Dm9 | Ebmaj7 | Gm9 | Bbmaj7 | Em7b5 | A7sus4");
    s.on(flute).line(
        Flute,
        0.64,
        0,
        "A4:2 D5:1 E5:1 | F5:2 Eb5:2 | A4:2 D5:1 F5:1 | G5:1.5 F5:.5 Eb5:2
        | D5:1.5 F5:.5 A5:2 | G5:3 F5:1 | E5:2 D5:1 Bb4:1 | D5:2 E5:2",
    );
    s.on(choir).pad(Choir, 0.36, 3, "F3");
    s.on(bed).pad(Pad, 0.36, 3, "A3").arp(Strings, 0.38, "C2", 4.0, "0");
    s.on(harp).arp(Harp, 0.38, "D3", 0.5, ". . 2 . 4 . 5 .");
    s.on(skins).drum(Taiko, 0.36, 0.5, "x..o....").drum(FrameDrum, 0.36, 0.5, "..t...t.");
    s.on(pulse).arp(Bass, 0.46, "C2", 0.5, "0 . . 0 . . 2 .");
    s.on(bowls).line(Bell, 0.38, 0, "D4:4 | r:4 | r:4 | r:4 | G4:4 | r:4 | E4:4 | r:4");

    s.section("light", "Dm9 | Am7 | C | Bbmaj7 | Gm7 | Am7 | Bbmaj7 | A7sus4");
    s.on(solo).line(
        Celesta,
        0.70,
        0,
        "D5:1.5 E5:.5 F5:2 | A5:1.5 F5:.5 E5:2 | C5:1.5 D5:.5 E5:2 | F5:1.5 E5:.5 D5:2
        | G5:1.5 A5:.5 Bb5:2 | C6:1.5 Bb5:.5 A5:2 | D6:1.5 C6:.5 Bb5:1 F5:1 | D5:2 E5:2",
    );
    s.on(flute).line(Flute, 0.48, 0, "r:2 D4:1.5 E4:.5 | E4:2 A4:2 | G4:2 C4:1.5 D4:.5 | D4:2 F4:2 | G4:2 D5:2 | E5:2 C5:2 | D5:2 F5:2 | E5:4");
    s.on(bed).hairpin(0.8, 1.0).pad(Pad, 0.40, 4, "A3").arp(Strings, 0.38, "C2", 4.0, "0");
    s.on(strings).hairpin(0.7, 1.1).pad(Strings, 0.44, 4, "A3");
    s.on(choir).pad(Choir, 0.32, 3, "D3");
    s.on(harp).arp(Harp, 0.40, "D3", 0.5, "0 . . 4 . 5 . .");
    s.on(skins).drum(Taiko, 0.40, 0.5, "x..o..o.").drum(FrameDrum, 0.36, 0.5, "..t...t.");
    s.on(pulse).arp(Bass, 0.48, "C2", 0.5, "0 . . 0 2 . 0 .");

    s.section("rest", "Dm9 | % | Dm9 | A7sus4");
    s.on(bed).hairpin(1.0, 0.8).pad(Pad, 0.46, 4, "A3").arp(Strings, 0.34, "A1", 4.0, "0");
    s.on(bowls).line(Bell, 0.48, 0, "D4:4 | r:4 | A4:4 | r:4");
    s.on(solo).line(Harp, 0.44, 0, "r:1 D5:.5 E5:.5 A5:2 | r:4 | r:1 D5:.5 E5:.5 F5:2 | r:4");
    s.on(skins).drum(Rim, 0.34, 0.25, "................|........x.....o.");
    s.on(pulse).arp(Bass, 0.44, "A1", 0.5, "0 . . . . . 2 .");

    s.free("D5 | %");
    let edge = s.layer(Layer::new("edge", -5.0).cell(2).wide(0.6).hall(0.6).fade(Peril, 0.15, 0.60).fade(Danger, 0.7, 0.4));
    s.on(edge).line(Tremolo, 0.50, 0, "A5+D6:4 | G5+D6:4");
    let heart = s.layer(Layer::new("heart", -6.0).rate(Low).hall(0.1).fade(Peril, 0.35, 0.80));
    s.on(heart).drum(Heart, 0.80, 0.25, "X.x.....X.x.....");
    s.also(heart, |l| l.fade(Wounded, 0.35, 0.70));

    s.free("Dm | %");
    let hunted = s.layer(Layer::new("hunted", -2.0).hall(0.4).fade(Danger, 0.10, 0.30));
    s.on(hunted).line(Spiccato, 0.56, 0, "D3:.25 D3 D3 F3 D3 D3 E3 D3 D3 D3 D3 F3 D3 D3 C3 D3 | D3:.25 D3 D3 F3 D3 D3 E3 D3 A3 F3 E3 D3 F3 E3 D3 C3");
    let drone = s.layer(Layer::new("drone", -5.0).rate(Low).cell(2).wide(0.4).hall(0.5).fade(Danger, 0.10, 0.30));
    s.on(drone).line(Strings, 0.50, 0, "D2+A2:8").drum(Taiko, 0.36, 0.5, "x.....o.");
    let chase = s.layer(Layer::new("chase", -1.0).cell(2).hall(0.4).fade(Danger, 0.35, 0.60));
    s.on(chase).drum(MidDrum, 0.50, 0.25, "x..x..x.x..x.oxx").drum(HighDrum, 0.40, 0.25, "..oo.ox...oo.ox.").drum(Taiko, 0.60, 0.5, "X..x..X.");
    s.on(chase).line(Horn, 0.60, 0, "A3:2 Bb3:2 | A3:2 C4:1 Bb3:1");

    wonder(&mut s, "D5 | % | % | %", "D5:.5 A5 D6 G6 r D6 A6 r | D6:.5 A5 G5 D6 A5 D6 G6 r | A5:.5 D6 r A6 G6 D6 A5 r | D6:.5 G6 A6 D7 r:2", 8.0);
    s.free("Dm | Bbmaj7/D | Gm6/D | A7sus4/D");
    let ache = s.layer(Layer::new("ache", -3.0).rate(Low).cell(2).wide(0.4).hall(0.6).fade(Wounded, 0.35, 0.60).fade(Danger, 0.30, 0.10));
    s.on(ache).pad(Pad, 0.44, 3, "F3").arp(Strings, 0.36, "D2", 4.0, "0");
    s.on(ache).line(Strings, 0.62, 0, "r:1 D3:1 E3:1 F3:1 | A3:2 F3:2 | r:1 G3:1 Bb3:1 A3:1 | G3:2 E3:2");
    s
}

fn combat() -> Piece {
    let gallop = "0! . 0 0 2! . 0 0 3! . 0 2 4! . 2 0";
    let mut s = Piece::new(Music::Combat, 150.0, 4);
    s.db = -1.0;
    s.loops = vec![(4, 48)];
    let ostinato = s.layer(Layer::new("ostinato", -3.5).pan(-0.2).hall(0.25));
    let bass = s.layer(Layer::new("bass", -6.5).rate(Low).hall(0.1));
    let taiko = s.layer(Layer::new("taiko", -3.5).hall(0.2).fade(Danger, -0.4, 0.30));
    let mids = s.layer(Layer::new("mids", -4.5).hall(0.22).pan(-0.1).fade(Danger, 0.10, 0.40).fade(Wounded, 1.3, 0.6));
    let highs = s.layer(Layer::new("highs", -9.0).rate(High).pan(0.3).hall(0.15).fade(Danger, 0.30, 0.60).fade(Wounded, 1.2, 0.5));
    let air = s.layer(Layer::new("air", -8.0).rate(High).pan(0.15).hall(0.25).fade(Danger, 0.05, 0.40));
    let strings = s.layer(Layer::new("strings", 0.0).cell(2).pan(-0.2).wide(0.5).hall(0.35).fade(Danger, -0.2, 0.35).fade(Wounded, 1.2, 0.5).melody());
    let horns = s.layer(Layer::new("horns", -2.0).cell(2).pan(0.25).hall(0.35).fade(Danger, 0.35, 0.65).fade(Wounded, 1.1, 0.5));
    let chords = s.layer(Layer::new("chords", -7.0).rate(Low).wide(0.8).hall(0.4).fade(Danger, -0.4, 0.3));
    let choir = s.layer(Layer::new("choir", -5.0).rate(Low).cell(2).wide(0.8).hall(0.5).fade(Danger, 0.60, 0.90));
    let stabs = s.layer(Layer::new("stabs", -4.0).pan(0.1).hall(0.3).fade(Danger, 0.70, 0.95));

    s.section("call", "Dm | % | Bb | C");
    s.on(air).hit(Cymbal, 0.62, 0.0);
    s.on(ostinato).arp(Spiccato, 0.66, "D3", 0.25, gallop);
    s.on(bass).arp(Bass, 0.70, "A1", 0.5, "0! . 0 . 0! . 0 0");
    s.on(taiko).drum(Taiko, 0.92, 0.25, "X.....X...X.x...|X.....X...X.x.xx");
    s.on(mids).drum(MidDrum, 0.60, 0.25, "....x.....x...x.");
    s.on(highs).drum(HighDrum, 0.42, 0.25, "x.oox.oox.oox.xx");
    s.on(chords).pad(Strings, 0.40, 3, "A3");
    s.on(stabs).line(Brass, 0.70, 0, "D3+A3+D4:.5 r:3 A3:.5 | r:4 | Bb2+F3+D4:.5 r:3.5 | C3+G3+E4:.5 r:3.5");

    let call = "D5:1.5 E5:.5 F5:2 | A5:1.5 F5:.5 E5:2 | D5:1.5 E5:.5 F5:1 Bb5:1 | G5:1.5 A5:.5 G5:1 E5:1
        | F5:1.5 G5:.5 A5:2 | C6:1.5 A5:.5 G5:2 | Bb5:1.5 A5:.5 G5:1 D5:1 | E5:2 C#5:2
        | D5:1.5 E5:.5 F5:2 | A5:1.5 F5:.5 E5:2 | D5:1.5 E5:.5 F5:1 Bb5:1 | G5:1.5 A5:.5 G5:1 E5:1
        | F5:1.5 D5:.5 F5:1 A5:1 | G5:1.5 E5:.5 G5:1 C6:1 | D6:3 A5:1 | C#6:2 A5:2";
    s.section("theme", "Dm | Am7 | Bbmaj7 | C | Dm | Am7 | Gm7 | A7 | Dm | Am7 | Bbmaj7 | C | Bbmaj7 | C | Dm | A7");
    s.on(strings).hairpin(0.75, 1.0).line(Strings, 0.76, 0, call);
    s.on(horns).octave(-1).line(Horn, 0.88, 0, call);
    s.on(chords).pad(Strings, 0.38, 3, "A3");
    s.on(ostinato).arp(Spiccato, 0.62, "D3", 0.25, gallop);
    s.on(bass).arp(Bass, 0.70, "A1", 0.5, "0! . 0 . 0! . 0 0");
    s.on(taiko).drum(Taiko, 0.88, 0.25, "X.....X...X.x...|X.....X...X.x.xx");
    s.on(mids).drum(MidDrum, 0.56, 0.25, "....x.....x...x.|....x.....x..xxx");
    s.on(highs).drum(HighDrum, 0.40, 0.25, "x.oox.oox.oox.xx").drum(Shaker, 0.36, 0.5, "xoxoxoxo");
    s.on(stabs).line(
        Brass,
        0.72,
        0,
        "D3+A3+D4:.5 r:3.5 | r:3 A3+E4:.5 r:.5 | Bb2+F3+D4:.5 r:3.5 | r:3 C3+G3+E4:.5 r:.5 | D3+A3+F4:.5 r:3.5 | r:3 A3+E4:.5 r:.5 | G2+D3+Bb3:.5 r:3.5 | A2+E3+C#4:1 r:2 A3+C#4:.5 r:.5
        | D3+A3+D4:.5 r:3.5 | r:3 A3+E4:.5 r:.5 | Bb2+F3+D4:.5 r:3.5 | r:3 C3+G3+E4:.5 r:.5 | Bb2+F3+D4:1 r:3 | C3+G3+E4:1 r:3 | D3+A3+F4:2 r:2 | A2+E3+C#4:2 r:2",
    );
    s.on(air).swell_out(0.5);

    s.section("chase", "Gm7 | % | Dm | % | Ebmaj7 | % | Dm | % | Bb | C | A7sus4 | A7");
    s.on(air).hit(Cymbal, 0.48, 0.0).swell_out(0.62);
    s.on(strings).line(
        Strings,
        0.80,
        0,
        "G5:.75 F5:.75 D5:.5 G5:1 Bb5:1 | Bb5:.75 A5:.75 G5:.5 D5:2 | F5:.75 E5:.75 D5:.5 F5:1 A5:1 | A5:.75 G5:.75 F5:.5 D5:2
        | G5:.75 F5:.75 Eb5:.5 G5:1 Bb5:1 | D6:.75 Bb5:.75 G5:.5 Eb5:2 | F5:.75 E5:.75 D5:.5 A5:2 | r:4
        | Bb5:1.5 A5:.5 F5:2 | C6:1.5 Bb5:.5 G5:2 | D6:2 A5:2 | C#6:4",
    );
    s.on(horns).line(Horn, 0.78, 3, "r:1 A3:1 D4:2 | r:4 | r:1 G3:1 Bb3:2 | r:4 | r:1 D4:.5 E4:.5 F4:1 A4:1 | Bb4:2 D4:2 | C5:2 E4:2 | D5:4 | C#5:4");
    s.on(ostinato).arp(Spiccato, 0.60, "D3", 0.25, "0! . . 0! . . 2 . 3! . 2 . 0 . 0 .");
    s.on(bass).arp(Bass, 0.70, "A1", 0.25, "0! . . 0! . . 0 . 0! . . . 0 . 0 .");
    s.on(taiko).drum(Taiko, 0.88, 0.25, "X..X..x.X...x.x.");
    s.on(mids).drum(MidDrum, 0.50, 0.25, "..x..x......x.xx");
    s.on(highs).hairpin(0.7, 1.1).drum(HighDrum, 0.42, 0.25, "xoxoxoxoxoxoxxxx");
    s.on(chords).pad(Strings, 0.40, 3, "A3");

    let hope = "F5:1.5 G5:.5 A5:2 | C6:1.5 A5:.5 G5:2 | E5:1.5 F5:.5 G5:1 C6:1 | A5:4
        | F5:1.5 G5:.5 A5:2 | C6:1.5 D6:.5 E6:2 | D6:3 A5:1 | D6:4
        | F5:1.5 G5:.5 A5:2 | C6:1.5 A5:.5 G5:2 | E5:1.5 F5:.5 G5:1 C6:1 | A5:2 D6:2
        | Bb5:1.5 A5:.5 G5:1 D5:1 | Bb5:1.5 C6:.5 D6:2 | E6:2 D6:2 | C#6:4";
    s.section("hope", "Bbmaj7 | C | Am7 | Dm | Bbmaj7 | C | Dm | % | Bbmaj7 | C | Am7 | Dm | Gm7 | % | A7sus4 | A7");
    s.on(air).hit(Cymbal, 0.62, 0.0).hit(Cymbal, 0.48, 32.0);
    s.on(strings).line(Strings, 0.84, 0, hope);
    s.on(horns).octave(-1).line(Horn, 0.80, 0, hope);
    s.on(choir).pad(Choir, 0.50, 4, "A3");
    s.on(chords).pad(Strings, 0.36, 3, "A3");
    s.on(ostinato).arp(Spiccato, 0.62, "D3", 0.25, gallop);
    s.on(bass).arp(Bass, 0.72, "A1", 0.5, "0! . 0 . 0! . 0 0");
    s.on(taiko).drum(Taiko, 0.92, 0.25, "X.....X...X.x...|X.....X...X.x.xx");
    s.on(mids).drum(MidDrum, 0.56, 0.25, "....x.....x...x.|....x.....x..xxx");
    s.on(highs).drum(HighDrum, 0.40, 0.25, "x.oox.oox.oox.xx").drum(Shaker, 0.36, 0.5, "xoxoxoxo");
    s.on(stabs).line(
        Brass,
        0.66,
        0,
        "Bb2+F3+D4:3 r:1 | C3+G3+E4:3 r:1 | A2+E3+C4:3 r:1 | D3+A3+F4:3 r:1 | Bb2+F3+D4:3 r:1 | C3+G3+E4:3 r:1 | D3+A3+F4:4 | r:2 A3+D4:1 A3+F4:1
        | Bb2+F3+D4:3 r:1 | C3+G3+E4:3 r:1 | A2+E3+C4:3 r:1 | D3+A3+F4:3 r:1 | G2+D3+Bb3:3 r:1 | G2+D3+Bb3:3 r:1 | A2+E3+D4:4 | A2+E3+C#4:3 r:1",
    );

    s.free("D5 | %");
    let edge = s.layer(Layer::new("edge", -6.0).cell(2).wide(0.6).hall(0.5).fade(Peril, 0.30, 0.80));
    s.on(edge).line(Tremolo, 0.50, 0, "A5+D6:8");
    let heart = s.layer(Layer::new("heart", -6.0).rate(Low).hall(0.1).fade(Wounded, 0.35, 0.70));
    s.on(heart).drum(Heart, 0.9, 0.5, "X.x.....");
    s.free("Dm | % | % | %");
    let ache = s.layer(Layer::new("ache", -4.0).rate(Low).cell(4).wide(0.7).hall(0.6).fade(Wounded, 0.40, 0.80));
    s.on(ache).line(Choir, 0.50, 0, "D3+A3:16").line(Strings, 0.44, 0, "D2:16");
    s
}

fn boss() -> Piece {
    /// One third of a beat: the whole piece marches in triplets.
    const T: f32 = 1.0 / 3.0;
    let march = "0! 0 0 2! 0 0 3! 0 0 2! 1 0";
    let mut s = Piece::new(Music::Boss, 126.0, 4);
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
    let mut s = Piece::new(Music::Victory, 72.0, 4);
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
