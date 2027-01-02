//! The mine and its last train: a crew song for a machine with a limp. Muted brass tells the joke, the hammer comes in late, and the gallery
//! repeats the end of every line.
//!
//! - Explore (B flat mixolydian with a low sixth, 4/4, swung): every second bar trips over 3+3+2. Daylight falls in from D flat.
//! - Temple (B flat with a low second as well, 3/4, bars as long as outside): the same notes as a slow waltz among the lamps.
//! - Combat (B flat, a shuffle a third faster): the crew song shouted, daylight as its bridge.
//!
//! The Dawn motif lies under the daylight, one note for each bar or two in the low brass.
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

/// Off-beats fall on the last third of the beat.
const SWING: f32 = 1.0 / 6.0;
const THIRD: f32 = 1.0 / 3.0;
/// Two wheels go over each gap in the rails.
const JOINTS: &str = "..tt....tt..";

/// Notes that come late still end on the beat, so that one player never holds two at once.
fn in_time(mut s: Piece) -> Piece {
    let swing = s.swing;
    for n in s.layers.iter_mut().flat_map(|l| &mut l.notes) {
        let end = n.at - swing + n.len;
        if (n.at.fract() - 0.5 - swing).abs() < 0.01 && (end - end.round()).abs() < 0.01 {
            n.len -= swing;
        }
    }
    s
}

/// A line for muted brass: what ends in `!` opens the mute, the rest stays behind it. Every note needs its length.
fn mute(s: &mut Piece, shut: f32, open: f32, line: &str) {
    let only = |loud: bool| {
        let word = |t: &str| match (t.strip_suffix('!'), t.split_once(':')) {
            (Some(t), _) if loud => t.to_string(),
            (None, Some(_)) if !loud => t.to_string(),
            (_, Some((_, len))) => format!("r:{}", len.trim_end_matches('!')),
            _ => t.to_string(),
        };
        line.split_whitespace().map(word).collect::<Vec<_>>().join(" ")
    };
    s.line(MuteBrass, shut, 0, &only(false)).line(MuteBrass, open, 0, &only(true));
}

/// Short chords of three notes, none below `lowest`, on the half beats marked with `x`. Rich chords leave their root to the bass.
fn chop(s: &mut Piece, layer: usize, inst: Inst, vel: f32, lowest: u8, pattern: &str) {
    let &(_, bar, bars) = s.sections.last().expect("a section");
    let steps: Vec<char> = pattern.chars().filter(|c| !matches!(c, ' ' | '|')).collect();
    for i in (0..(2 * bars * s.meter) as usize).filter(|i| steps[i % steps.len()] == 'x') {
        let at = (bar * s.meter) as f32 + i as f32 / 2.0;
        let chord = s.chords.iter().rev().find(|c| c.at <= at).expect("a chord");
        let tones = if chord.tones.len() > 3 { &chord.tones[1..] } else { &chord.tones[..] };
        let keys: Vec<u8> = (lowest..).filter(|k| tones.contains(&(k % 12))).take(3).collect();
        let at = if i % 2 == 1 { at + s.swing } else { at };
        s.layers[layer].notes.extend(keys.iter().map(|&key| Note { at, len: 0.5, key, vel, inst }));
    }
}

fn first(song: &str) -> &str {
    &song[..song.match_indices('|').nth(7).expect("sixteen bars").0]
}
fn second(song: &str) -> &str {
    &song[song.match_indices('|').nth(7).expect("sixteen bars").0 + 1..]
}

// The song, in two halves of eight bars. It is sung from B flat to B flat with one sour note.
const CREW: &str = "Bb | Ebm Bb | Bb7 | Ebm Bb | Ebm | Ab Fm | Cm7b5 Ab | Bb | Bb | Ebm Bb | Bb7 | Ebm Bb | Ebm | Bb7 | Ab7 | Bb";
const SONG: &str = "Bb4:1 Bb4:.5 D5:.5 F5:1 D5:1 | Gb5:2! F5:.5 D5:.5 r:1 | r:.5 Bb4:.5 D5:.5 F5:.5 Ab5:1 F5:1 | Gb5:1! F5:.5 Eb5:.5 D5:1 r:1
    | Eb5:1 Eb5:.5 Gb5:.5 Bb5:1! Gb5:1 | Ab5:1.5! Gb5:.5 F5:2 | Eb5:.5 D5:.5 C5:1 Ab4:1 C5:1 | Bb4:2 r:2
    | Bb4:1 Bb4:.5 D5:.5 F5:1 D5:1 | Gb5:2! F5:.5 D5:.5 r:1 | r:.5 Bb4:.5 D5:.5 F5:.5 Bb5:1! Ab5:1 | Gb5:1! Ab5:.5 Gb5:.5 F5:2
    | Eb5:1 Gb5:.5 Eb5:.5 Bb4:1 Eb5:1 | D5:1 F5:.5 D5:.5 Ab4:1 D5:1 | C5:.5 D5:.5 Eb5:.5 C5:.5 Ab4:1 C5:1 | Bb4:1 r:1 Bb3:1! r:1";
const BASS: &str = "Bb1:2 F2:1.5 Ab2:.5 | Gb2:1.5 Eb2:1.5 Bb1:1 | Bb1:2 D2:1 F2:1 | Gb2:1.5 Eb2:1.5 D2:1
    | Eb2:2 Bb2:1.5 Gb2:.5 | Ab2:1.5 F2:1.5 C2:1 | C2:2 Ab1:1.5 C2:.5 | Bb1:1.5 F2:1.5 Bb1:1
    | Bb1:2 F2:1.5 Ab2:.5 | Gb2:1.5 Eb2:1.5 Bb1:1 | Bb1:2 D2:1 F2:1 | Gb2:1.5 Eb2:1.5 D2:1
    | Eb2:2 Gb2:1.5 Bb2:.5 | Ab2:1.5 F2:1.5 D2:1 | Ab1:2 C2:1 Eb2:1 | Bb1:1.5 F2:1.5 Bb1:1";
/// Daylight at the top of the shaft.
const SKY: &str = "Db | Ab/C | Bbm7 | Ab | Gbmaj7 | Db/F | Ebm7 | Ab7sus4 | Db | Ab/C | Bbm7 | Fm7 | Gbmaj7 | Ab | Bb | %";
const DAY: &str = "F5:2 Ab5:1 F5:1 | Eb5:3 C5:.5 Eb5:.5 | Db5:2 F5:1 Db5:1 | C5:3 r:1
    | Bb4:1 Db5:1 F5:1 Ab5:1 | Ab5:2.5 Gb5:.5 F5:1 | Gb5:1.5 F5:.5 Eb5:1 Db5:1 | Eb5:3 r:1
    | F5:2 Ab5:1 Bb5:1 | C6:2.5 Bb5:.5 Ab5:1 | Bb5:1.5 Ab5:.5 F5:1 Db5:1 | Eb5:2 C5:2
    | Db5:1 Eb5:1 F5:1 Bb5:1 | Ab5:2.5 Gb5:.5 Eb5:1 | D5:4 | F5:2 r:2";

fn explore() -> Piece {
    let quiet = |l: Layer| parts::calm(l).fade(Peril, 0.7, 0.3);
    let mut s = Piece::new(Music::Explore, 104.0, 4, "Bb");
    s.db = 0.3;
    s.swing = SWING;
    s.entries = vec![0, 8, 36];
    let hum = s.layer(parts::calm(Layer::new("hum", -9.0).rest().rate(Low).wide(0.7).hall(0.6)).fade(Peril, 1.5, 0.2));
    let drip = s.layer(parts::calm(Layer::new("drip", -13.0).rest().rate(Low).cell(4).pan(0.5).hall(0.85)));
    let far = s.layer(parts::calm(Layer::new("far", -12.0).cell(2).pan(-0.4).hall(0.85)));
    let solo = s.layer(quiet(Layer::new("solo", -3.0).rate(Low).cell(2).pan(0.1).hall(0.5)).fade(Motion, 0.50, 0.20).pass(0, 2).melody());
    let brass = s.layer(quiet(Layer::new("brass", -2.0).rate(Low).cell(2).pan(0.1).hall(0.35)).fade(Motion, 0.20, 0.50).pass(0, 2).melody());
    let box_ = s.layer(quiet(Layer::new("box", -3.0).rate(Low).cell(2).pan(-0.15).hall(0.35)).pass(1, 2).melody());
    let day = s.layer(quiet(Layer::new("day", -2.5).rate(Low).cell(4).pan(-0.15).hall(0.4)).pass(0, 2).melody());
    let both = s.layer(quiet(Layer::new("both", -2.5).rate(Low).cell(4).pan(-0.15).hall(0.4)).melody());
    let whistle = s.layer(quiet(Layer::new("whistle", -3.0).rate(Low).cell(4).pan(0.2).hall(0.6)).pass(1, 2).melody());
    let echo = s.layer(quiet(Layer::new("echo", -11.0).rate(Low).cell(4).pan(-0.6).hall(0.9)));
    let bass = s.layer(parts::calm(Layer::new("bass", -3.0).rate(Low).hall(0.15)).fade(Motion, 0.05, 0.35).fade(Peril, 0.8, 0.4));
    let pump = s.layer(quiet(Layer::new("pump", -5.5).rate(Low).pan(-0.3).hall(0.2)).fade(Motion, 0.15, 0.50));
    let low = s.layer(quiet(Layer::new("low", -4.5).rate(Low).cell(2).pan(0.3).hall(0.4)).fade(Motion, 0.25, 0.55));
    let rails = s.layer(quiet(Layer::new("rails", -5.5).cell(2).hall(0.2)).fade(Motion, 0.35, 0.70));
    let chug = s.layer(quiet(Layer::new("chug", -6.5).rate(Low).pan(0.35).hall(0.25)).fade(Motion, 0.55, 0.90));
    let hammer = s.layer(quiet(Layer::new("hammer", -6.5).cell(2).pan(-0.2).hall(0.3)).fade(Motion, 0.70, 1.0));

    let drops = "r:1 F6:.34 r:2.66 | r:2.5 Bb5:.5 r:1 | r:4 | r:.34 Ab6:.33 F6:.33 r:3 | r:3 Bb6:1 | r:4 | r:1.5 F6:.5 r:2 | r:4";
    let blows = "........|....X..t|........|........";
    // Trips in every second bar.
    let off = ". . x . . . x . | . x . . x . . x";
    let steps = "x...x..o|x..x..x.";
    let roll = |s: &mut Piece, gain: f32| {
        s.on(rails).hairpin(gain, gain).drum(FrameDrum, 0.46, 0.5, steps).drum(Rim, 0.28, THIRD, JOINTS);
        s.on(chug).hairpin(gain, gain).arp(Marimba, 0.42, "Bb3", 0.5, "1 3 2 3 1 3 2 4");
        s.on(hammer).hairpin(gain, gain).drum(Anvil, 0.44, 0.5, "..x...x.|..x....X").line(Anvil, 0.34, 0, "r:1.5 Eb4:.5 r:2 | r:3 Eb4:.5 r:.5");
    };

    s.section("shaft", "Bb7 | % | Bb | Ebm/Bb | Bb7 | % | Gb | Ab");
    s.on(hum).pad(Choir, 0.36, 3, "D3");
    s.on(drip).line(Marimba, 0.42, 0, drops);
    s.on(far).drum(Anvil, 0.50, 0.5, blows);
    s.on(solo).octave(-1);
    mute(&mut s, 0.42, 0.62, "r:4 | r:4 | r:1 Bb4:.5 D5:.5 F5:1 D5:1 | Gb5:3! r:1 | r:4 | r:4 | r:1 Bb4:.5 Db5:.5 Gb5:1 F5:1 | Eb5:3! r:1");
    s.on(echo).line(MuteBrass, 0.34, 0, "r:4 | r:4 | r:4 | r:3 Gb4:1 | r:4 | r:4 | r:4 | r:3 Eb4:1");
    s.on(bass).hairpin(0.75, 0.75).line(Upright, 0.62, 0, "Bb1:3 r:1 | r:2.5 F2:.5 Ab2:1 | Bb1:3 r:1 | r:2.5 Gb2:.5 Eb2:1 | Bb1:3 r:1 | r:2.5 F2:.5 Ab2:1 | Gb2:3 Db2:1 | Ab2:2 Eb2:1 C2:1");
    chop(&mut s, pump, SqueezeBox, 0.44, 57, ". . . . . . x . | . . . . . . . .");
    roll(&mut s, 0.7);

    // At first only the brass, the bass and the wheels; the crew joins at the second verse.
    let tails = "r:4 | r:3 F5:.5 D5:.5 | r:4 | r:3 Eb5:.5 D5:.5 | r:4 | r:4 | r:4 | r:1 Ab4:1 C5:1 Bb4:1";
    let plain = |song: &str| song.replace('!', "").replace("Bb3:1", "r:1");
    s.section("shift", first(CREW));
    s.on(drip).line(Marimba, 0.42, 0, drops);
    s.on(far).drum(Anvil, 0.50, 0.5, blows);
    s.on(solo).octave(-1);
    mute(&mut s, 0.44, 0.64, first(SONG));
    s.on(brass);
    mute(&mut s, 0.48, 0.76, first(SONG));
    s.on(box_).line(SqueezeBox, 0.60, 0, &plain(first(SONG)));
    s.on(echo).line(MuteBrass, 0.38, 0, tails);
    s.on(bass).line(Upright, 0.62, 0, first(BASS));
    roll(&mut s, 0.9);

    s.section("all hands", second(CREW));
    s.on(hum).pad(Choir, 0.36, 3, "D3");
    s.on(drip).line(Marimba, 0.42, 0, drops);
    s.on(far).drum(Anvil, 0.50, 0.5, blows);
    s.on(solo).octave(-1);
    mute(&mut s, 0.44, 0.64, second(SONG));
    s.on(brass);
    mute(&mut s, 0.48, 0.76, second(SONG));
    s.on(box_).line(SqueezeBox, 0.60, 0, &plain(second(SONG)));
    s.on(echo).line(MuteBrass, 0.38, 0, tails);
    s.on(bass).line(Upright, 0.62, 0, second(BASS));
    chop(&mut s, pump, SqueezeBox, 0.44, 57, off);
    roll(&mut s, 1.0);

    s.section("haul", "Bb7 | % | Gb | Ab | Bb7 | % | Gb | Ab | Ebm | % | Cm7b5 | Fm7");
    s.on(drip).line(Marimba, 0.42, 0, drops);
    s.on(far).drum(Anvil, 0.50, 0.5, blows);
    s.on(bass).hairpin(1.05, 1.05).line(
        Upright,
        0.62,
        0,
        "Bb1:1 Bb1:.5 D2:.5 F2:1.5 Ab2:.5 | Bb2:1.5 Ab2:1.5 F2:1 | Gb2:1 Gb2:.5 Db2:.5 Bb1:1.5 Db2:.5 | Ab2:1.5 Eb2:1.5 C2:1
        | Bb1:1 Bb1:.5 D2:.5 F2:1.5 Ab2:.5 | Bb2:1.5 Ab2:1.5 F2:1 | Gb2:1 Gb2:.5 Db2:.5 Bb1:1.5 Db2:.5 | Ab2:1.5 Eb2:1.5 C2:1
        | Eb2:1 Eb2:.5 Gb2:.5 Bb2:1.5 Gb2:.5 | Eb2:1.5 Bb1:1.5 Eb2:1 | C2:1 C2:.5 Eb2:.5 Gb2:1.5 C2:.5 | F2:1.5 C2:1.5 F2:1",
    );
    s.on(low).line(
        LowBrass,
        0.52,
        0,
        "r:1 Bb2:.5 r:.5 D3:.5 r:.5 F3:.5 r:.5 | Ab3:1.5 F3:1 r:1.5 | r:1 Db3:.5 r:.5 Gb3:.5 r:.5 Bb3:.5 r:.5 | Ab3:1.5 Eb3:1 r:1.5
        | r:1 Bb2:.5 r:.5 D3:.5 r:.5 F3:.5 r:.5 | Ab3:1.5 F3:1 r:1.5 | r:1 Db3:.5 r:.5 Gb3:.5 r:.5 Bb3:.5 r:.5 | Ab3:1.5 Eb3:1 r:1.5
        | Gb3:3 r:1 | r:1.5 Bb3:.5 Gb3:1 Eb3:1 | Eb3:3 r:1 | r:1.5 Ab3:.5 F3:1 C3:1",
    );
    // She is not the only one who finds it funny.
    s.on(echo).line(MuteBrass, 0.62, 0, "r:4 | r:2 Ab4:.5 r:.5 F4:.5 r:.5 | r:4 | r:2 Ab4:.5 Gb4:.5 Eb4:1 | r:4 | r:2 Ab4:.5 r:.5 F4:.5 r:.5 | r:4 | r:2 Ab4:.5 Gb4:.5 Eb4:1 | r:4 | r:4 | r:4 | r:4");
    chop(&mut s, pump, SqueezeBox, 0.44, 57, off);
    roll(&mut s, 1.05);

    s.section("daylight", SKY);
    s.on(drip).line(Marimba, 0.42, 0, drops);
    s.on(day).line(SqueezeBox, 0.62, 0, first(DAY));
    s.on(whistle).line(Ocarina, 0.55, 0, first(DAY));
    s.on(both).line(SqueezeBox, 0.62, 8, second(DAY));
    s.on(low).line(
        LowBrass,
        0.42,
        0,
        "Db3:4 | Eb3:4 | F3:4 | Ab3:4 | F3:8 | Eb3:8 | Db3:4 | C3:4 | Db3:4 | C3:4 | Bb2:4 | C3:4 | D3:4 | F3:2 D3:2",
    );
    s.on(bass).hairpin(0.95, 0.95).line(
        Upright,
        0.62,
        0,
        "Db2:2 Ab2:1.5 F2:.5 | C2:2 Eb2:1 Ab2:1 | Bb1:2 F2:1.5 Db2:.5 | Ab1:2 C2:1 Eb2:1 | Gb2:2 Db2:1.5 Gb2:.5 | F2:2 Ab2:1 F2:1 | Eb2:2 Bb2:1.5 Gb2:.5 | Ab2:2 Eb2:1 Ab1:1
        | Db2:2 Ab2:1.5 F2:.5 | C2:2 Eb2:1 Ab2:1 | Bb1:2 F2:1.5 Db2:.5 | F2:2 C2:1 Ab2:1 | Gb2:2 Db2:1.5 Gb2:.5 | Ab2:2 Eb2:1 C2:1 | Bb1:2 F2:1.5 Ab2:.5 | Bb2:1 Ab2:1 F2:1 D2:1",
    );
    // The machine runs evenly here.
    chop(&mut s, pump, Guitar, 0.42, 57, ". . x . . . x .");
    s.on(rails).drum(FrameDrum, 0.46, 0.5, "x...x...").drum(Rim, 0.28, THIRD, JOINTS);
    s.on(chug).arp(Marimba, 0.42, "Bb3", 0.5, "1 3 2 3 1 3 2 4");
    s.on(hammer).line(Anvil, 0.30, 0, &["r:1.5 Eb4:.5 r:2"; 16].join(" | "));

    s.section("gallery", "Ebm | % | Bb | % | Ab | % | Gb | Fm7");
    s.on(hum).hairpin(0.9, 0.7).pad(Choir, 0.36, 3, "D3");
    s.on(drip).line(Marimba, 0.42, 0, drops);
    s.on(far).drum(Anvil, 0.50, 0.5, blows);
    let call = "Eb5:1 Eb5:.5 Gb5:.5 Bb5:1 r:1 | r:4 | D5:1 D5:.5 F5:.5 Ab5:1 r:1 | r:4 | C5:1 C5:.5 Eb5:.5 Ab5:1 r:1 | r:4 | Db5:1.5 Bb4:.5 Gb4:1 r:1 | F4:3 r:1";
    s.on(solo).octave(-1);
    mute(&mut s, 0.42, 0.60, call);
    s.on(brass);
    mute(&mut s, 0.40, 0.60, call);
    s.on(box_).line(SqueezeBox, 0.60, 0, call);
    s.on(echo).line(MuteBrass, 0.36, 0, "r:3 Eb5:.5 Gb5:.5 | Bb5:1 r:3 | r:3 D5:.5 F5:.5 | Ab5:1 r:3 | r:3 C5:.5 Eb5:.5 | Ab5:1 r:3 | r:4 | r:4");
    s.on(bass).hairpin(0.75, 0.75).line(Upright, 0.62, 0, "Eb2:2 r:2 | r:2 Gb2:1 Eb2:1 | Bb1:2 r:2 | r:2 Bb1:1 C2:1 | Ab1:2 r:2 | r:2 Ab1:1 Bb1:1 | Gb2:2 r:2 | F2:2 C2:1 A1:1");
    s.on(rails).drum(Rim, 0.28, THIRD, JOINTS);

    s.section("last shift", first(CREW));
    s.on(drip).line(Marimba, 0.42, 0, drops);
    s.on(far).drum(Anvil, 0.50, 0.5, blows);
    s.on(solo).octave(-1);
    mute(&mut s, 0.44, 0.64, first(SONG));
    s.on(brass);
    mute(&mut s, 0.48, 0.76, first(SONG));
    s.on(box_).line(SqueezeBox, 0.60, 0, &plain(first(SONG)));
    s.on(echo).line(MuteBrass, 0.38, 0, tails);
    s.on(bass).line(Upright, 0.62, 0, first(BASS));
    chop(&mut s, pump, SqueezeBox, 0.44, 57, off);
    roll(&mut s, 1.0);

    s.section("whistle blows", second(CREW));
    let home = "r:1 Bb4:.5 D5:.5 F5:.5 Gb5:.5 F5:.5 D5:.5 | Gb5:2! F5:1 r:1 | r:1 D5:.5 F5:.5 Bb5:1! Ab5:1 | Gb5:.5 Ab5:.5 Gb5:.5 Eb5:.5 F5:2
        | Gb5:1.5! Eb5:.5 Bb4:1 r:1 | F5:1.5! D5:.5 Ab4:1 r:1 | Eb5:1.5! C5:.5 Ab4:.5 C5:.5 D5:1 | Bb4:1 r:1 Bb3:1! r:1";
    s.on(hum).hairpin(1.0, 1.2).pad(Choir, 0.36, 3, "D3");
    s.on(drip).line(Marimba, 0.42, 0, drops);
    s.on(far).drum(Anvil, 0.50, 0.5, blows);
    s.on(solo).octave(-1);
    mute(&mut s, 0.44, 0.64, home);
    s.on(brass);
    mute(&mut s, 0.48, 0.76, home);
    s.on(box_).line(SqueezeBox, 0.60, 0, &plain(second(SONG)));
    s.on(echo).line(MuteBrass, 0.38, 0, "r:4 | r:3 F5:1 | r:4 | r:4 | r:3 Gb4:1 | r:3 F4:1 | r:4 | r:3 Bb4:1");
    s.on(low).line(LowBrass, 0.44, 0, "F3:4 | Gb3:2 F3:2 | Ab3:4 | Gb3:2 F3:2 | Gb3:4 | F3:4 | Eb3:4 | D3:4");
    s.on(bass).hairpin(1.05, 1.05).line(Upright, 0.62, 0, second(BASS));
    chop(&mut s, pump, SqueezeBox, 0.44, 57, off);
    roll(&mut s, 1.1);

    moods(&mut s, "Bb5 | % | % | %");
    parts::ache(&mut s, "Ebm | % | Abm6 | Bb", 4, 0.5)
        .line(Choir, 0.36, 0, "Bb2+Gb3:8 | B2+Ab3:4 | Bb2+F3:4")
        .line(SqueezeBox, 0.52, 0, "Bb4:1.5 Db5:.5 Gb4:2 | r:2 Gb4:1 Eb4:1 | F4:1.5 Ab4:.5 B4:2 | Bb4:3 r:1");
    in_time(s)
}

/// What the mine does to her: the cable over the shaft sings, somebody tiptoes, a lamp glitters. In bars of four.
fn moods(s: &mut Piece, over: &str) {
    let trill = |keys: &str| vec![format!("{keys}:.33333"); 12].join(" ");
    let (one, two) = (trill("F5+Bb5"), trill("Gb5+Bb5"));
    parts::edge(s, over, 1, 0.55).line(Santur, 0.42, 0, &format!("{one} | {two} | {one} | {two}"));
    parts::heart(s, 0.25, "X.x.........X.x.");
    parts::hunted(s, over, 2, 0.3)
        .line(Upright, 0.66, 0, "Bb1:.5 r:1 Bb1:.5 r:.5 B1:.5 Bb1:1 | r:1.5 Bb1:.5 Db2:1 B1:1 | Bb1:.5 r:1 Bb1:.5 r:.5 B1:.5 Bb1:1 | r:1.5 F2:.5 E2:1 Db2:1")
        .line(Pizzicato, 0.56, 0, "r:.5 Bb2:.5 r:1 Db3:.5 r:.5 B2:.5 r:.5 | r:.5 Bb2:.5 r:3 | r:.5 Bb2:.5 r:1 Db3:.5 r:.5 B2:.5 r:.5 | r:.5 F3:.5 E3:.5 r:.5 Db3:.5 r:.5 B2:.5 r:.5");
    parts::drone(s, 2, 0.5).line(LowBrass, 0.40, 0, "Bb1+F2:7 r:1 | Bb1+F2:7 r:1").drum(Taiko, 0.34, 0.5, "x......o");
    parts::chase(s, 2, 0.3)
        .drum(Anvil, 0.56, 0.5, "..X...X.|..X..X.t")
        .drum(MidDrum, 0.52, 0.5, "x..x.ox.|x..x..xx")
        .line(MuteBrass, 0.80, 0, "r:4 | r:1 Bb4:.5 B4:.5 Bb4:1 r:1 | r:4 | r:1 Bb4:.5 Db5:.5 E4:1 r:1");
    parts::glow(s, over, 4).line(Chime, 0.42, 0, "Bb5:1 D6:.5 F6:.5 r:2 | Ab6:2 r:2 | r:1 F6:.5 D6:.5 Bb5:2 | r:4");
    parts::voices(s, 4).line(Choir, 0.36, 0, "Bb3+Ab4:16");
}

// The same notes as the song, in threes.
const LAMPS: &str = "Bb7 | Ebm | Bb7 | Ebm | Bmaj7 | Abm6 | Bb7sus4 | Bb | Bb7 | Ebm | Ebm7/Db | Bmaj7 | Abm7 | Bb7sus4 | Bdim7 | Bb";
const WALTZ: &str = "Bb4:1.5 D5:.5 F5:1 | Gb5:2 Eb5:1 | Bb4:1.5 D5:.5 Ab5:1 | Gb5:2 r:1 | Eb5:1.5 Gb5:.5 Bb5:1 | Ab5:2 F5:1 | Eb5:1 Gb5:1 F5:1 | D5:2 r:1
    | Bb4:1.5 D5:.5 F5:1 | Gb5:2 Eb5:1 | Gb5:1.5 Ab5:.5 Bb5:1 | B5:2 Bb5:1 | Bb5:1 Ab5:1 Gb5:1 | F5:2 Eb5:1 | D5:1.5 F5:.5 B4:1 | Bb4:2 r:1";
const GLIMMER: &str = "Gb | Db/F | Bmaj7 | Gb/Bb | Abm7 | Db7sus4 | Db7 | Gb | Gb | Gb/Bb | Abm7 | Bmaj7 | Bb7 | % | Bdim7 | Bb";

fn temple() -> Piece {
    let quiet = |l: Layer| parts::calm(l).fade(Peril, 0.8, 0.4);
    let mut s = Piece::new(Music::Temple, 78.0, 3, "Bb");
    s.db = 0.5;
    let hum = s.layer(parts::calm(Layer::new("hum", -8.0).rest().rate(Low).wide(0.7).hall(0.7)).fade(Peril, 1.5, 0.2));
    let drip = s.layer(parts::calm(Layer::new("drip", -12.0).rest().rate(Low).cell(4).pan(0.5).hall(0.9)));
    let bell = s.layer(parts::calm(Layer::new("bell", -11.0).rate(Low).cell(4).pan(-0.4).hall(0.8)));
    let tune = s.layer(quiet(Layer::new("tune", -4.5).rate(Low).cell(4).pan(-0.1).hall(0.5)).melody());
    let box_ = s.layer(quiet(Layer::new("box", -4.5).rate(Low).cell(2).pan(-0.1).hall(0.5)).pass(0, 2).melody());
    let reed = s.layer(quiet(Layer::new("reed", -4.0).rate(Low).cell(2).pan(0.1).hall(0.5)).pass(1, 2).melody());
    let lights = s.layer(quiet(Layer::new("lights", -5.5).rate(Low).pan(0.3).hall(0.55)).fade(Motion, 0.10, 0.45));
    let bass = s.layer(quiet(Layer::new("bass", -4.0).rate(Low).hall(0.25)).fade(Motion, 0.25, 0.55));
    let pump = s.layer(quiet(Layer::new("pump", -7.0).cell(2).pan(-0.25).hall(0.35)).fade(Motion, 0.45, 0.80));

    let drops = "r:3 | r:1.5 F6:1 r:.5 | r:3 | r:.5 Bb6:.5 F6:1 r:1 | r:2 Bb5:1 | r:3 | r:1 Ab6:1 r:1 | r:3";
    let work = |s: &mut Piece| {
        s.on(pump).drum(FrameDrum, 0.44, 0.5, "x....o|x..o..").drum(Anvil, 0.30, 0.5, "....t.|......").drum(Rim, 0.26, 0.5, "..t.t.|..t.tt");
    };
    let waltz = |s: &mut Piece| {
        s.on(lights).arp(Flageolet, 0.44, "Bb4", 1.0, ". 1 2").arp(Guitar, 0.36, "Bb3", 1.0, ". 1 1").arp(Guitar, 0.36, "Bb3", 1.0, ". 2 2");
    };
    // The bass leans on the third beat, and under the pump it trips.
    let lilt = "0 . . . 2 .";

    s.section("open", "Bb | % | Bmaj7/Bb | % | Bb | % | Abm6/Bb | Bb");
    s.on(hum).pad(Choir, 0.36, 3, "D3");
    s.on(drip).line(Marimba, 0.44, 0, drops);
    s.on(bell).line(TubularBell, 0.40, 0, "Bb4:3 | r:3 | r:3 | r:3 | F4:3 | r:3 | r:3 | r:3");
    s.on(lights).arp(Flageolet, 0.44, "Bb4", 1.0, ". 1 .");
    s.on(bass).arp(Upright, 0.54, "F1", 0.5, "0 . . . . .");
    work(&mut s);

    // One lamp, and then the whole row. The second time a reed lights the first.
    s.section("lamp", first(LAMPS));
    s.on(box_).line(SqueezeBox, 0.52, 0, first(WALTZ));
    s.on(reed).octave(-1).line(Chalumeau, 0.58, 0, first(WALTZ));
    s.on(drip).line(Marimba, 0.44, 0, drops);
    s.on(bell).line(TubularBell, 0.40, 7, "r:1 F4:2");
    waltz(&mut s);
    s.on(bass).line(Upright, 0.54, 0, "Bb1:2 Ab2:1 | Gb2:2 Eb2:1 | D2:2 F2:1 | Eb2:2 Bb1:1 | B1:2 Gb2:1 | Ab1:2 F2:1 | Bb1:2 Eb2:1 | D2:2 Bb1:1");
    work(&mut s);

    s.section("lamps", second(LAMPS));
    s.on(tune).line(SqueezeBox, 0.52, 0, second(WALTZ));
    s.on(drip).line(Marimba, 0.44, 0, drops);
    s.on(bell).line(TubularBell, 0.40, 7, "r:1 F4:2");
    waltz(&mut s);
    s.on(bass).line(Upright, 0.54, 0, "Bb1:2 Ab2:1 | Gb2:2 Eb2:1 | Db2:2 Bb1:1 | B1:2 Gb2:1 | Ab1:2 B1:1 | Bb1:2 Eb2:1 | B1:2 F2:1 | Bb1:3");
    work(&mut s);

    // By the water under the floor, where the brass of the crew has found its way too.
    s.section("pump", "Ebm | % | Fm7b5/Eb | % | Ebm | % | Bmaj7 | Bb7 | Abm | % | Ebm | % | Bmaj7 | Abm6 | Bb7 | %");
    s.on(hum).pad(Choir, 0.36, 3, "D3");
    s.on(drip).line(Marimba, 0.44, 0, &format!("{drops} | {drops}"));
    s.on(bell).line(TubularBell, 0.40, 0, "Eb4:3").line(TubularBell, 0.40, 8, "Ab4:3");
    s.on(tune).line(MuteBrass, 0.46, 8, "Eb4:1.5 B4:.5 Ab4:1 | Gb4:2 r:1 | Bb3:1.5 Gb4:.5 Eb4:1 | Db4:2 r:1 | B3:1.5 Eb4:.5 Gb4:1 | B4:2 Ab4:1 | F4:1 D4:1 Ab4:1 | F4:3");
    s.on(lights).arp(Marimba, 0.44, "Eb3", 0.5, "0 . 2 . 1 .");
    s.on(bass).arp(Upright, 0.54, "F1", 0.5, "0 . . 0 . .");
    work(&mut s);

    let glimmer = "Db5:1.5 Gb5:.5 Bb5:1 | Ab5:2 F5:1 | Gb5:1.5 F5:.5 Eb5:1 | Db5:2 r:1 | B4:1.5 Eb5:.5 Ab5:1 | Ab5:2 Gb5:1 | F5:1.5 Gb5:.5 Ab5:1 | Gb5:2 r:1
        | Db5:1.5 Gb5:.5 Bb5:1 | Db6:2 Bb5:1 | B5:1.5 Bb5:.5 Ab5:1 | Gb5:2 Eb5:1 | D5:1.5 Eb5:.5 F5:1 | Ab5:2 F5:1 | F5:1.5 D5:.5 B4:1 | D5:3";
    s.section("glimmer", GLIMMER);
    s.on(hum).hairpin(0.9, 1.15).pad(Choir, 0.36, 3, "D3");
    s.on(drip).line(Marimba, 0.44, 0, &format!("{drops} | {drops}"));
    s.on(tune).line(SqueezeBox, 0.52, 0, glimmer);
    waltz(&mut s);
    s.on(bass).arp(Upright, 0.54, "F1", 0.5, lilt);
    work(&mut s);

    s.section("alone", "Bb | % | Bb7 | Ebm | Bmaj7/Bb | % | Abm6/Bb | Bb");
    s.on(hum).hairpin(1.0, 0.7).pad(Choir, 0.36, 3, "D3");
    s.on(drip).line(Marimba, 0.44, 0, drops);
    s.on(bell).line(TubularBell, 0.40, 0, "Bb4:3 | r:3 | r:3 | r:3 | Gb4:3 | r:3 | r:3 | r:3");
    s.on(tune).line(SqueezeBox, 0.44, 0, "r:3 | r:3 | Bb4:1.5 D5:.5 F5:1 | Gb5:2 r:1 | r:3 | r:3 | Eb5:1 B4:1 F5:1 | D5:2 r:1");
    s.on(bass).arp(Upright, 0.54, "F1", 0.5, "0 . . . . .");

    let trill = |keys: &str| vec![format!("{keys}:.25"); 12].join(" ");
    let over = "Bb5 | % | % | %";
    parts::edge(&mut s, over, 1, 0.65).line(Santur, 0.42, 0, &format!("{0} | {1} | {0} | {1}", trill("F5+Bb5"), trill("Gb5+Bb5")));
    parts::heart(&mut s, 0.25, "X.x.........");
    parts::hunted(&mut s, over, 2, 0.4)
        .line(Upright, 0.66, 0, "Bb1:1 r:.5 Bb1:.5 B1:1 | r:1 Db2:.5 r:.5 B1:1 | Bb1:1 r:.5 Bb1:.5 B1:1 | r:1 F2:.5 r:.5 E2:1")
        .line(Pizzicato, 0.56, 0, "r:.5 Bb2:.5 r:1 Db3:.5 r:.5 | r:.5 Bb2:.5 r:2 | r:.5 Bb2:.5 r:1 Db3:.5 r:.5 | r:.5 F3:.5 E3:.5 r:.5 B2:.5 r:.5");
    parts::drone(&mut s, 2, 0.6).line(LowBrass, 0.40, 0, "Bb1+F2:5 r:1 | Bb1+F2:5 r:1").drum(Taiko, 0.34, 0.5, "x....o");
    parts::chase(&mut s, 2, 0.4)
        .drum(Anvil, 0.56, 0.5, "..X.X.|..X..t")
        .drum(MidDrum, 0.52, 0.5, "x.ox.x|x.xx.x")
        .line(MuteBrass, 0.80, 0, "r:3 | Bb4:.5 B4:.5 Bb4:1 r:1 | r:3 | Bb4:.5 Db5:.5 E4:1 r:1");
    parts::glow(&mut s, over, 4).line(Chime, 0.42, 0, "Bb5:.5 D6:.5 F6:2 | r:3 | Ab6:1 F6:1 D6:1 | r:3");
    parts::voices(&mut s, 4).line(Choir, 0.36, 0, "Ab3+Ab4:12");
    parts::ache(&mut s, "Ebm | % | Abm6/Eb | Bb7/D", 4, 0.6)
        .line(Choir, 0.36, 0, "Eb3+Gb3:6 | Eb3+Ab3:3 | D3+Ab3:3")
        .line(SqueezeBox, 0.48, 0, "Bb4:1.5 Gb4:.5 Eb4:1 | r:3 | B4:1.5 Ab4:.5 F4:1 | D4:2 r:1");
    s
}

fn combat() -> Piece {
    let mut s = Piece::new(Music::Combat, 138.0, 4, "Bb");
    s.swing = SWING;
    s.db = 0.5;
    s.loops = vec![(4, 44)];
    let riff = s.layer(Layer::new("riff", -5.0).rate(Low).pan(-0.2).hall(0.2));
    let bass = s.layer(Layer::new("bass", -6.0).rate(Low).hall(0.1));
    let taiko = s.layer(Layer::new("taiko", -4.0).rate(Low).cell(2).hall(0.2).fade(Danger, -0.4, 0.30));
    let hammer = s.layer(Layer::new("hammer", -6.5).cell(2).pan(0.15).hall(0.25).fade(Danger, 0.10, 0.40).fade(Wounded, 1.3, 0.6));
    let snare = s.layer(Layer::new("snare", -9.0).cell(2).pan(-0.25).hall(0.18).fade(Danger, 0.30, 0.60).fade(Wounded, 1.2, 0.5));
    let air = s.layer(Layer::new("air", -8.0).rate(High).pan(0.15).hall(0.25).fade(Danger, 0.05, 0.40));
    let song = s.layer(Layer::new("song", 0.0).rate(Low).pan(0.1).hall(0.3).fade(Danger, -0.2, 0.35).fade(Wounded, 1.2, 0.5).melody());
    let crowd = s.layer(Layer::new("crowd", -3.0).rate(Low).pan(-0.15).wide(0.3).hall(0.3).fade(Danger, 0.35, 0.65).fade(Wounded, 1.1, 0.5));
    let pump = s.layer(Layer::new("pump", -8.0).rate(Low).pan(-0.35).hall(0.25).fade(Danger, -0.4, 0.3));
    let crew = s.layer(Layer::new("crew", -5.0).rate(Low).wide(0.7).hall(0.45).fade(Danger, 0.60, 0.90));
    let stabs = s.layer(Layer::new("stabs", -5.0).rate(Low).pan(0.25).hall(0.3).fade(Danger, 0.70, 0.95));

    let drive = |s: &mut Piece| {
        s.on(riff).arp(Spiccato, 0.62, "Bb2", 0.5, "0! 0 1 0 2 0 3 2");
        s.on(bass).arp(Bass, 0.70, "E1", 0.5, "0! . 0 0 . 0 2 .").arp(Upright, 0.66, "E1", 0.5, "0! . . 0 . . 2 .");
        s.on(hammer).drum(Anvil, 0.70, 0.5, "..X...X.|..X..X.t").drum(MidDrum, 0.56, 0.5, ".x.xx.xx");
        s.on(snare).drum(FieldDrum, 0.50, THIRD, "x..X.xx..X.x|x..X.xx.xXxx");
        chop(s, pump, SqueezeBox, 0.52, 53, ". x . x . x . x");
    };

    let heave = |s: &mut Piece| {
        s.on(taiko).drum(Taiko, 0.90, 0.5, "X..x..x.|X..X..Xx");
    };

    s.section("alarm", "Bb7 | % | Gb | F7");
    drive(&mut s);
    heave(&mut s);
    s.on(air).hit(Cymbal, 0.54, 0.0).swell_out(0.56);
    s.on(crowd).line(Brass, 0.66, 0, "r:4 | r:1 F4:.5 Ab4:.5 F4:1 r:1 | r:4 | r:1 F4:.5 Eb5:.5 C5:1 A4:1");

    s.section("heave", CREW);
    drive(&mut s);
    heave(&mut s);
    s.on(song).line(MuteBrass, 0.86, 0, &SONG.replace('!', "").replace("Bb3:1", "r:1"));
    s.on(crowd).octave(-1).line(Brass, 0.72, 0, &SONG.replace('!', "").replace("Bb3:1", "r:1"));
    let hey = "r:4 | r:3 D4+F4:.5 r:.5 | r:4 | r:3 D4+F4:.5 r:.5";
    s.on(crew).line(Choir, 0.60, 0, &format!("{hey} | r:4 | r:2 C4+F4:2 | r:4 | r:2 D4+F4:.5 r:.5 D4+F4:.5 r:.5 | {hey} | Bb3+Eb4:4 | Ab3+D4:4 | Ab3+C4:4 | r:2 D4+F4:.5 r:.5 D4+F4:.5 r:.5"));
    s.on(stabs).line(
        LowBrass,
        0.80,
        0,
        "Bb2+F3:.5 r:3.5 | Gb3:1 r:2 Bb2+F3:.5 r:.5 | r:4 | Gb3:1 r:2 Bb2+F3:.5 r:.5 | Eb3+Bb3:.5 r:3.5 | Ab2+Eb3:.5 r:1 F3:.5 r:2 | r:4 | Bb2+F3:.5 r:1 Bb2+F3:.5 r:1 Bb2:1
        | Bb2+F3:.5 r:3.5 | Gb3:1 r:2 Bb2+F3:.5 r:.5 | r:4 | Gb3:1 r:2 Bb2+F3:.5 r:.5 | Eb3+Bb3:.5 r:3.5 | D3+Ab3:.5 r:3.5 | Ab2+Eb3:.5 r:3.5 | Bb2+F3:.5 r:1 Bb2+F3:.5 r:1 Bb2:1",
    );
    s.on(air).hit(Cymbal, 0.54, 0.0);

    s.section("carts", "Ebm | % | Bb7 | % | Abm | Bb7 | Gb | F7");
    drive(&mut s);
    s.on(taiko).drum(Taiko, 0.90, 0.5, "X.xxX.xx|X.xxX.X.");
    let carts = "Eb5:.5 Gb5:.5 Bb5:1 r:.5 Bb5:.5 Gb5:1 | Eb5:2 r:2 | D5:.5 F5:.5 Ab5:1 r:.5 Ab5:.5 F5:1 | D5:2 r:2
        | Ab5:1.5 Gb5:.5 Eb5:1 B4:1 | D5:1 F5:1 Ab5:2 | Bb5:1.5 Ab5:.5 Gb5:1 Db5:1 | A5:2 C6:2";
    s.on(song).line(MuteBrass, 0.88, 0, carts);
    s.on(crowd).line(Brass, 0.74, 0, "r:4 | r:1 Bb4:.5 Gb4:.5 Eb4:1 r:1 | r:4 | r:1 Ab4:.5 F4:.5 D4:1 r:1 | Eb4:4 | F4:4 | Gb4:4 | Eb4:2 F4:2");
    s.on(crew).line(Choir, 0.60, 0, "r:4 | r:2 Bb3+Eb4:2 | r:4 | r:2 D4+F4:2 | r:4 | r:4 | r:4 | r:2 C4+F4:2");
    s.on(stabs).line(LowBrass, 0.82, 0, "Eb3+Bb3:.5 r:3.5 | r:3 Eb3:.5 Gb3:.5 | Bb2+Ab3:.5 r:3.5 | r:3 D3:.5 F3:.5 | Ab2+Eb3:1.5 r:2.5 | Bb2+F3:1.5 r:2.5 | Gb2+Db3:1.5 r:2.5 | F2+C3:1.5 r:.5 F2+C3:1 A2:1");
    s.on(air).hit(Cymbal, 0.54, 0.0).swell_out(0.56);

    s.section("daylight", "Db | Ab/C | Bbm7 | Ab | Gbmaj7 | Db/F | Gb | Ab");
    drive(&mut s);
    heave(&mut s);
    let day = "F5:2 Ab5:1 F5:1 | Eb5:3 C5:.5 Eb5:.5 | Db5:2 F5:1 Db5:1 | C5:3 r:1 | Bb4:1 Db5:1 F5:1 Ab5:1 | Ab5:2.5 Gb5:.5 F5:1 | Gb5:1.5 F5:.5 Gb5:1 Bb5:1 | C6:2.5 Bb5:.5 Ab5:1";
    s.on(song).line(MuteBrass, 0.90, 0, day);
    s.on(crowd).line(Brass, 0.80, 0, day);
    s.on(crew).line(Choir, 0.60, 4, "Bb3+Gb4:4 | Ab3+F4:4 | Bb3+Gb4:4 | C4+Ab4:4");
    s.on(stabs).line(LowBrass, 0.70, 4, "Gb2:4 | F2:4 | Gb2:4 | Ab2:4");
    s.on(air).hit(Cymbal, 0.54, 0.0).swell_out(0.56);

    // Only the machine, and the crew that pulls with it.
    s.section("buffers", "Bb7 | % | % | % | Ebm | % | Bb7 | F7");
    drive(&mut s);
    s.on(taiko).drum(Taiko, 0.90, 0.5, "X...X...|X.X.X.xx");
    s.on(song).line(MuteBrass, 0.84, 0, "r:4 | r:2 Gb5:1 F5:.5 D5:.5 | r:4 | r:2 Gb5:1 F5:.5 D5:.5 | r:4 | r:2 Bb5:1 Gb5:.5 Eb5:.5 | r:4 | C5:1 Eb5:1 A5:2");
    s.on(crowd).line(Brass, 0.70, 0, "r:4 | r:4 | r:4 | r:4 | r:4 | r:4 | r:4 | A4:1 C5:1 F5:2");
    s.on(crew).line(Choir, 0.66, 0, "r:1 Bb3+F4:.5 r:1 Bb3+F4:.5 r:1 | r:4 | r:1 Bb3+F4:.5 r:1 Bb3+F4:.5 r:1 | r:4 | r:1 Bb3+Gb4:.5 r:1 Bb3+Gb4:.5 r:1 | r:4 | r:1 Bb3+F4:.5 r:1 Bb3+F4:.5 r:1 | A3+C4+F4:4");
    s.on(stabs).line(LowBrass, 0.84, 0, "Bb2:.5 r:.5 Bb2:.5 D3:.5 F3:1 r:1 | r:4 | Bb2:.5 r:.5 Bb2:.5 D3:.5 F3:1 r:1 | r:4 | Eb3:.5 r:.5 Eb3:.5 Gb3:.5 Bb3:1 r:1 | r:4 | Bb2:.5 r:.5 Bb2:.5 D3:.5 F3:1 r:1 | F2+C3:2 r:2");
    s.on(air).hit(Cymbal, 0.54, 0.0).swell_out(0.56);

    let trill = |keys: &str| vec![format!("{keys}:.33333"); 12].join(" ");
    parts::fight::edge(&mut s, "Bb5 | %", 1, 0.5).line(Santur, 0.50, 0, &format!("{} | {}", trill("F5+Bb5"), trill("Gb5+Bb5")));
    parts::fight::heart(&mut s, 0.5, "X.x.....");
    parts::fight::ache(&mut s, "Bb | % | % | %", 4, 0.6).line(Choir, 0.46, 0, "Bb2+F3:16").line(SqueezeBox, 0.50, 0, "r:1 Bb4:2 B4:1 | Bb4:3 r:1 | r:1 F4:2 Gb4:1 | F4:3 r:1");
    in_time(s)
}
