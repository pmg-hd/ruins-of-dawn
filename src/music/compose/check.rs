//! Nobody can listen to a test, so these measure: harmony on paper, and level, silence and reactions in the sound itself.
//!
//! What is checked for every level can be done for one alone: `MUSIC_THEME=canopy cargo test --release music::`.
use super::{
    Part, bake,
    band::Inst,
    name, parts_asked_for,
    score::{Layer, Note, Piece},
    stage::{Desk, Stage, bank},
    themes, written,
};
use crate::{
    music::{
        Mood, Shared, Sting, Theme,
        bank::{Axis, Index, Moment, Shelf},
        director::MAX_LAYERS,
        player::Player,
    },
    types::Music,
};
use std::sync::{Arc, mpsc::sync_channel};
use tono_core::dsp::{dbfs, loudness_lufs_gated};

/// Marenza with something going on in the fights, which most tests listen to.
pub fn mood(scene: Music) -> Mood {
    let danger = if matches!(scene, Music::Combat | Music::Boss) { 0.6 } else { 0.0 };
    Mood { theme: Theme::Harbour, scene, danger, motion: 0.8, ..Mood::default() }
}
pub fn sides(x: &[f32]) -> [Vec<f32>; 2] {
    [0, 1].map(|c| x.iter().skip(c).step_by(2).copied().collect())
}
pub fn lufs(x: &[f32]) -> f32 {
    let [l, r] = sides(x);
    loudness_lufs_gated(&[&l, &r], 48_000)
}
pub fn rms(x: &[f32]) -> f32 {
    dbfs((x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt())
}

// ---------- On paper ----------

/// Every piece of the parts that were asked for, with a name for messages.
fn on_paper() -> Vec<(String, Piece)> {
    let of = |part: Part| written(part).0.into_iter().map(move |p| (format!("{} {:?}", name(part), p.music), p));
    parts_asked_for().into_iter().flat_map(of).collect()
}

/// Beats in which the ear hears a note as held: where the metre counts eighths, they are more.
fn held(p: &Piece) -> f32 {
    0.95 * (0.4 / p.beat_secs()).max(1.0)
}

/// Plays the harmony, so its notes belong to the chord; the overlays over a pedal and the melodies are looser.
fn follows(l: &Layer) -> bool {
    l.cycle == 0 && !l.melody
}

#[test]
fn melodies_agree_with_the_harmony() {
    for (name, p) in on_paper() {
        let long = 2.0 * held(&p);
        for l in p.layers.iter().filter(|l| l.melody) {
            let strong: Vec<_> = l.notes.iter().filter(|n| n.at % p.meter as f32 == 0.0 || n.len >= long).collect();
            let fits = |n: &&&Note| p.chords.iter().any(|c| c.at <= n.at + 0.01 && c.at + c.len > n.at + 0.01 && c.contains(n.key));
            let share = strong.iter().filter(fits).count() as f32 / strong.len().max(1) as f32;
            assert!(share > 0.72, "{name} {}: only {share:.2} of the strong notes are in the chord", l.name);
        }
    }
}

/// Beats on which two held notes of layers that sound together rub a semitone apart without being part of the chord.
fn clashes(p: &Piece) -> Vec<String> {
    let mut out = vec![];
    let long = held(p) - 0.05;
    for beat in 0..p.beats_total() as u32 {
        let at = beat as f32 + 0.5;
        let chord = p.chords.iter().find(|c| c.at <= at && c.at + c.len > at).unwrap();
        let sounding = |l: &'_ Layer| -> Vec<(u8, &'static str)> {
            let at = if l.cycle > 0 { at % (l.cycle * p.meter) as f32 } else { at };
            let held = |n: &&Note| !n.inst.is_drum() && n.len >= long && n.at <= at && n.at + n.len.min(12.0) > at;
            l.notes.iter().filter(held).map(|n| (n.key, l.name)).collect()
        };
        let notes: Vec<_> = p.layers.iter().filter(|l| l.cycle == 0 || l.name == "voices").flat_map(sounding).collect();
        let pairs = notes.iter().enumerate().flat_map(|(i, a)| notes[i + 1..].iter().map(move |b| (a, b)));
        let rub = |(a, b): &(&(u8, _), &(u8, _))| matches!(a.0.abs_diff(b.0), 1 | 13) && !(chord.contains(a.0) && chord.contains(b.0));
        if let Some((a, b)) = pairs.into_iter().find(rub) {
            out.push(format!("bar {} beat {}: {} {} against {} {}", beat / p.meter + 1, beat % p.meter + 1, a.1, a.0, b.1, b.0));
        }
    }
    out
}

#[test]
fn layers_do_not_rub() {
    for (name, p) in on_paper() {
        let found = clashes(&p);
        let share = found.len() as f32 / p.beats_total();
        println!("{name}: {:.1}% of the beats {found:#?}", share * 100.0);
        assert!(share < 0.06, "{name}");
    }
}

#[test]
fn accompaniment_plays_the_chords() {
    for (name, p) in on_paper() {
        let long = 2.0 * held(&p);
        for l in p.layers.iter().filter(|l| follows(l)) {
            let tonal: Vec<_> = l.notes.iter().filter(|n| !n.inst.is_drum() && n.len >= long && n.inst != Inst::Bell).collect();
            let wrong = tonal.iter().filter(|n| !p.chords.iter().any(|c| c.at < n.at + n.len && c.at + c.len > n.at + 0.01 && c.contains(n.key))).count();
            assert!(wrong as f32 <= 0.12 * tonal.len() as f32, "{name} {}: {wrong} of {}", l.name, tonal.len());
        }
    }
}

#[test]
fn pieces_begin_and_return_on_whole_cells() {
    for (name, p) in on_paper() {
        assert!(p.layers.len() <= MAX_LAYERS, "{name}: {} layers", p.layers.len());
        for l in &p.layers {
            assert!(!l.notes.is_empty(), "{name}: nothing is written for {}", l.name);
            assert!(l.cycle % l.cell == 0, "{name} {}: cells of {} bars in a loop of {}", l.name, l.cell, l.cycle);
        }
        let inside = |bar: &u32| p.loops.iter().any(|l| *bar < l.1);
        assert!(p.loops.iter().all(|l| l.0 < l.1 && l.1 <= p.bars && p.aligned(l.0) && p.aligned(l.1)), "{name}: loops {:?}", p.loops);
        for bar in p.entries.iter().chain(&p.returns) {
            assert!(inside(bar) && p.aligned(*bar), "{name}: a layer is in the middle of a cell in bar {bar}");
        }
        if matches!(p.music, Music::Explore | Music::Temple) {
            assert!(p.returns.len() > 1, "{name}: after a rest it always comes back in the same place, {:?}", p.returns);
            let quiet: Vec<&Layer> = p.layers.iter().filter(|l| l.rest).collect();
            assert!((1..=3).contains(&quiet.len()), "{name}: {} layers go on during a rest", quiet.len());
            // A rest lasts whole phrases of four bars, whether she walks or not.
            let steady = |l: &&Layer| l.cycle == 0 && 4 % l.cell == 0 && l.pass.is_none() && l.fades.iter().all(|f| f.0 != Axis::Motion);
            assert!(quiet.iter().all(steady), "{name}: what goes on during a rest has cells of 1, 2 or 4 bars, in every pass and at every pace");
        }
    }
}

#[test]
fn every_level_has_its_pieces() {
    for theme in parts_asked_for().into_iter().flatten() {
        let music: Vec<Music> = themes::of(theme).pieces.iter().map(|p| p.music).collect();
        for needed in [Music::Explore, Music::Temple, Music::Combat] {
            assert!(music.iter().filter(|m| **m == needed).count() == 1, "{}: {music:?}", theme.name());
        }
        assert!(!music.iter().any(|m| Theme::shares(*m)), "{}: {music:?}", theme.name());
    }
}

/// Levels of the layers of a level in a mood that lasts.
fn levels(theme: Theme, scene: Music, change: impl Fn(&mut Mood)) -> Vec<(String, f32)> {
    let mut desk = Desk::new(&[theme]);
    let mut mood = Mood { theme, motion: 0.0, ..mood(scene) };
    change(&mut mood);
    desk.run(9.0, mood, |_| false);
    desk.director.levels(&desk.shelf)
}

#[test]
fn every_axis_is_heard() {
    for theme in parts_asked_for().into_iter().flatten() {
        for scene in [Music::Explore, Music::Temple] {
            let still = levels(theme, scene, |_| {});
            let level = |l: &[(String, f32)], name: &str| l.iter().filter(|l| l.0 == name).map(|l| l.1).fold(0.0, f32::max);
            let alone: Vec<&str> = still.iter().filter(|l| l.1 > 0.5).map(|l| &*l.0).collect();
            assert!((1..=5).contains(&alone.len()), "{} {scene:?}: she stands still and hears {alone:?}", theme.name());
            let moods: [(&str, usize, fn(&mut Mood)); 5] = [
                ("motion", 2, |m| m.motion = 1.0),
                ("peril", 1, |m| m.peril = 1.0),
                ("danger", 1, |m| m.danger = 0.35),
                ("wounded", 1, |m| m.wounded = 0.9),
                ("wonder", 1, |m| m.wonder = 1.0),
            ];
            for (axis, least, change) in moods {
                let now = levels(theme, scene, change);
                let new = now.iter().filter(|l| l.1 > 0.8 && level(&still, &l.0) < 0.05).count();
                assert!(new >= least, "{} {scene:?}: {axis} brings in {new} layers", theme.name());
                let gone = still.iter().any(|l| l.1 > 0.5 && level(&now, &l.0) < 0.1);
                assert!(gone || !matches!(axis, "danger" | "wounded"), "{} {scene:?}: {axis} leaves everything as it was", theme.name());
            }
        }
        let sum = |danger: f32| levels(theme, Music::Combat, |m| m.danger = danger).iter().map(|l| l.1).sum::<f32>();
        assert!(sum(1.0) > sum(0.2) + 2.5, "{}: more enemies bring {} layers", theme.name(), sum(1.0) - sum(0.2));
    }
}

// ---------- The recordings ----------

/// Bytes that the recordings of one level may have, and all of them together with the shared ones.
const ROOM: usize = 2_600_000;
const ROOM_OF_ALL: usize = 33_000_000;

#[test]
fn everything_is_recorded() {
    let mut sum = 0;
    for part in parts_asked_for() {
        let (pieces, done) = written(part);
        let name = name(part);
        let Some(bank) = bank(part) else {
            assert!(!done, "{name}: written, but not recorded: MUSIC_THEME={name} cargo test --release bake_score -- --ignored --nocapture");
            continue;
        };
        assert!(done, "{name}: a stand-in has been recorded, take its files out of assets/music");
        let cues = super::cues(part, &pieces);
        let paper: Index = bake::draft(&mut Default::default(), &pieces, &cues);
        assert_eq!(bank.index.stamp, paper.stamp, "{name}: the notes have changed since they were recorded");
        let size = bank.blob.len() + serde_json::to_vec(&bank.index).unwrap().len();
        println!("{name}: {:.2} MB", size as f32 / 1e6);
        // Marenza was there before the limit.
        assert!(size <= if part == Some(Theme::Harbour) { 4_800_000 } else if part.is_none() { 5_000_000 } else { ROOM }, "{name}: {size} bytes");
        sum += size;
        for p in &bank.index.pieces {
            println!("    {:?}: {:.1} LUFS", p.music, p.lufs);
            if let Some((aim, off)) = bake::target(p.music).filter(|_| part.is_some()) {
                assert!((p.lufs - aim).abs() <= off, "{name} {:?}: {:.1} LUFS instead of {aim}", p.music, p.lufs);
            }
        }
    }
    assert!(sum <= ROOM_OF_ALL, "{sum} bytes");
}

#[test]
fn every_moment_has_its_cue() {
    for theme in parts_asked_for().into_iter().flatten() {
        let Desk { shelf, .. } = Desk::new(&[theme]);
        let find = |moment, music| {
            let spot = shelf.find(theme, music).expect("a piece");
            let cue = shelf.answer(theme, moment, Some(shelf.piece(spot).home));
            cue.unwrap_or_else(|| panic!("{}: no {moment:?} in {music:?}", theme.name()))
        };
        let heard = |stings: &[Sting], music| stings.iter().for_each(|s| _ = find(Moment::Sting(*s), music));
        for music in [Music::Explore, Music::Temple, Music::Combat, Music::Boss, Music::Title] {
            (0..4).for_each(|step| _ = find(Moment::Gem(step), music));
            heard(&[Sting::Death, Sting::Relic, Sting::FightWon], music);
        }
        for music in [Music::Explore, Music::Temple, Music::Combat, Music::Boss] {
            heard(&[Sting::Checkpoint, Sting::EnemyDown, Sting::NarrowEscape], music);
        }
        for music in [Music::Explore, Music::Temple, Music::Combat] {
            heard(&[Sting::Secret, Sting::PuzzleSolved], music);
        }
        // The bridge into the fight is in its key and comes out on one of its beats.
        let fight = shelf.piece(shelf.find(theme, Music::Combat).unwrap());
        let bridge = shelf.cue(find(Moment::Pickup(Music::Combat), Music::Combat));
        let beats = bridge.len as f64 / fight.beat();
        assert!(bridge.home == fight.home && (beats - beats.round()).abs() < 0.01, "{}: {beats} beats", theme.name());
        // What sounds alone needs no music around it.
        let empty = Shelf { common: shelf.common.clone(), ..Shelf::default() };
        assert!(empty.answer(theme, Moment::Sting(Sting::Death), None).is_some() && empty.answer(theme, Moment::Gem(0), None).is_none());
    }
}

// ---------- The performance ----------

#[test]
fn silent_until_loaded_and_any_length() {
    let mut player = Player::new(Arc::new(Shared::default()), sync_channel(1).1);
    let mut out = [1.0; 700];
    player.fill(&mut out);
    assert!(out.iter().all(|&v| v == 0.0));

    let [mut a, mut b] = [Stage::new(), Stage::new()];
    a.run(0.0, mood(Music::Title));
    b.run(0.0, mood(Music::Title));
    let (mut x, mut y) = (vec![0.0; 48_000], vec![0.0; 48_000]);
    a.player.fill(&mut x);
    y.chunks_mut(334).for_each(|c| b.player.fill(c));
    assert_eq!(x, y);
    assert!(rms(&x) > -45.0, "the title starts at once: {}", rms(&x));
}

#[test]
fn fights_start_quickly_and_end_slowly() {
    let mut s = Stage::new();
    s.run(6.0, mood(Music::Explore));
    assert_eq!(s.director().next(), Music::Explore);
    // A lone enemy at the edge of sight comes and goes.
    for _ in 0..8 {
        s.run(0.15, Mood { danger: 0.5, ..mood(Music::Combat) });
        s.run(0.5, mood(Music::Explore));
        assert_eq!(s.director().next(), Music::Explore);
    }
    s.run(0.4, mood(Music::Combat));
    assert_eq!(s.director().next(), Music::Combat);
    s.run(1.5, mood(Music::Combat));
    assert_eq!(s.director().playing(), Some(Music::Combat), "the fight music is there within a bar");
    // Short pauses do not end it.
    for _ in 0..4 {
        s.run(2.0, mood(Music::Explore));
        assert_eq!(s.director().next(), Music::Combat);
        s.run(0.5, mood(Music::Combat));
    }
    // And when it does end, nothing celebrates it.
    for _ in 0..28 {
        s.run(0.5, mood(Music::Explore));
        assert!(s.director().bridges.is_empty() || s.director().next() == Music::Combat);
    }
    assert_eq!(s.director().playing(), Some(Music::Explore));
}

#[test]
fn doors_and_deaths() {
    let mut s = Stage::new();
    s.run(3.0, mood(Music::Explore));
    s.run(0.8, mood(Music::Temple));
    assert_eq!(s.director().next(), Music::Explore, "a glimpse through the door is not a visit");
    s.run(4.0, mood(Music::Temple));
    assert_eq!(s.director().playing(), Some(Music::Temple));
    s.score.sting(Sting::Death);
    s.run(3.0, mood(Music::Temple));
    assert_eq!(s.director().playing(), None);
    s.run(3.5, mood(Music::Temple));
    assert_eq!(s.director().playing(), Some(Music::Temple));
}

#[test]
fn boss_changes_with_its_phase() {
    let mut s = Stage::new();
    s.run(4.0, mood(Music::Boss));
    for phase in 0..3 {
        s.run(5.0, Mood { phase, ..mood(Music::Boss) });
        assert_eq!(s.director().bar() / 16, phase as u32);
    }
}

#[test]
fn a_menu_covers_the_music() {
    let treble = |x: &[f32]| rms(&x.iter().zip(&x[2..]).map(|(a, b)| a - b).collect::<Vec<f32>>());
    let mut s = Stage::new();
    s.run(3.0, mood(Music::Combat));
    let open = s.run(3.0, mood(Music::Combat)).to_vec();
    s.run(1.0, Mood { muffled: true, ..mood(Music::Combat) });
    let covered = s.run(3.0, Mood { muffled: true, ..mood(Music::Combat) }).to_vec();
    let (darker, softer) = (treble(&open) - treble(&covered), rms(&open) - rms(&covered));
    assert!(darker > 12.0 && softer < 9.0, "{darker} dB less treble, {softer} dB softer");
}

#[test]
fn moods_travel_whole() {
    let m = Mood { theme: Theme::Home, scene: Music::Boss, danger: 1.0, peril: 0.2, wounded: 0.4, motion: 0.6, wonder: 0.0, phase: 2, muffled: true };
    assert_eq!(Mood::unpack(m.pack()), m);
}

#[test]
fn victory_over_the_guardian() {
    let mut s = Stage::new();
    s.run(6.0, mood(Music::Boss));
    s.score.sting(Sting::FightWon);
    // The guardian needs a moment to leave, and the hall is a temple.
    s.run(1.0, mood(Music::Boss));
    s.run(1.0, mood(Music::Temple));
    assert_eq!((s.director().next(), s.director().playing()), (Music::Temple, None), "the fanfare is heard to its end");
    assert!(s.director().bridges.iter().all(|b| b.level == 1.0));
    s.run(4.0, mood(Music::Temple));
    assert_eq!(s.director().playing(), Some(Music::Temple));
}

/// Two levels that differ only by name: the director cannot tell, so they show whose music plays.
fn two_levels() -> Stage {
    let marenza = bank(Some(Theme::Harbour)).expect("the recordings of Marenza");
    Stage::with(bank(None).unwrap(), vec![(Theme::Harbour, marenza.clone()), (Theme::Canopy, marenza)])
}
fn elsewhere(scene: Music) -> Mood {
    Mood { theme: Theme::Canopy, ..mood(scene) }
}

#[test]
fn another_level_is_another_place() {
    let mut s = two_levels();
    s.run(8.0, mood(Music::Explore));
    assert_eq!(s.director().heard(), [Theme::Harbour]);
    // The recordings of the next level take a while: the old music goes, and then there is silence.
    s.run_as_it_is(0.1, elsewhere(Music::Explore));
    assert_eq!(s.director().next(), Music::None);
    s.run_as_it_is(8.0, elsewhere(Music::Explore));
    assert!(s.director().heard().is_empty() && s.director().playing().is_none());
    let quiet = rms(s.run_as_it_is(1.0, elsewhere(Music::Explore)));
    assert!(quiet < -55.0, "{quiet}");
    s.run(0.5, elsewhere(Music::Explore));
    assert_eq!((s.director().playing(), s.director().heard()), (Some(Music::Explore), vec![Theme::Canopy]));
    assert_eq!(s.director().bar(), 0, "a new level begins at the beginning");

    // With the recordings at hand the old music ends on a bar line, and the two are never heard together.
    s.run(3.3, elsewhere(Music::Explore));
    for _ in 0..80 {
        s.run(0.1, mood(Music::Temple));
        assert!(s.director().heard().len() < 2, "{:?}", s.director().heard());
    }
    assert_eq!((s.director().playing(), s.director().heard()), (Some(Music::Temple), vec![Theme::Harbour]));
    // Nothing is left of the other level.
    assert!(s.player.shelf().themes.iter().flatten().all(|t| t.0 == Theme::Harbour));
}

#[test]
fn levels_change_in_the_middle_of_anything() {
    // From a fight, whose drums must not follow her home.
    let mut s = two_levels();
    s.run(6.0, mood(Music::Combat));
    s.run(4.0, elsewhere(Music::Explore));
    assert_eq!((s.director().playing(), s.director().heard()), (Some(Music::Explore), vec![Theme::Canopy]));
    // After the relic: the ending is the same everywhere and needs no recordings of a level.
    s.score.sting(Sting::Relic);
    s.run(12.0, elsewhere(Music::Victory));
    assert_eq!(s.director().playing(), Some(Music::Victory));
    s.run_as_it_is(3.0, mood(Music::Victory));
    assert_eq!(s.director().playing(), Some(Music::Victory));
    s.run(4.0, mood(Music::Explore));
    assert_eq!(s.director().heard(), [Theme::Harbour]);
    // To the title and back, and a level that begins indoors.
    s.run(3.0, mood(Music::Title));
    assert_eq!(s.director().playing(), Some(Music::Title));
    s.run(4.0, elsewhere(Music::Temple));
    assert_eq!((s.director().playing(), s.director().heard()), (Some(Music::Temple), vec![Theme::Canopy]));
    // Dying and trying again stays in the level.
    s.score.sting(Sting::Death);
    s.run(8.0, elsewhere(Music::Temple));
    assert_eq!((s.director().playing(), s.director().heard()), (Some(Music::Temple), vec![Theme::Canopy]));
    // Back and forth in a hurry.
    for i in 0..9 {
        s.run(0.4, if i % 2 == 0 { mood(Music::Explore) } else { elsewhere(Music::Explore) });
    }
    s.run(6.0, mood(Music::Explore));
    assert_eq!(s.director().heard(), [Theme::Harbour]);
}

#[test]
fn a_level_without_a_guardian_of_its_own_has_the_shared_one() {
    let Desk { shelf, .. } = Desk::new(&[Theme::Harbour]);
    let boss = shelf.find(Theme::Harbour, Music::Boss).unwrap();
    assert!(boss.bank == 0 && shelf.find(Theme::Orrery, Music::Boss).is_none(), "nobody knows yet what the sky brings");
}

/// Moods of a quiet walk, and when the music rested, from when to when, and where it came back.
fn rests(scene: Music, secs: f32) -> Vec<(f32, f32, u32)> {
    let mut desk = Desk::new(&[Theme::Harbour]);
    let walk = Mood { motion: 0.4, ..mood(scene) };
    let mut out = vec![];
    while desk.now < secs && desk.run(secs, walk, |d| d.resting()) {
        let from = desk.now;
        desk.run(60.0, walk, |d| !d.resting());
        out.push((from, desk.now, desk.director.bar()));
    }
    out
}

#[test]
fn music_rests_now_and_then() {
    for scene in [Music::Explore, Music::Temple] {
        let all = rests(scene, 3000.0);
        println!("{scene:?}: {all:?}");
        assert!(all.len() > 4 && all[0].0 > 240.0);
        assert!(all.iter().all(|r| (20.0..=40.5).contains(&(r.1 - r.0))));
        assert!(all.windows(2).all(|w| w[1].0 - w[0].1 > 200.0 && w[0].2 != w[1].2), "it comes back somewhere else");
        assert_eq!(all, rests(scene, 3000.0), "and the same way every time");
    }
}

#[test]
fn a_rest_is_nearly_silent() {
    let walk = Mood { motion: 0.4, ..mood(Music::Explore) };
    let mut s = Stage::new();
    while !s.director().resting() {
        s.run(1.0, walk);
        assert!(s.tape.len() < 96_000 * 400, "it never rests");
    }
    let before = lufs(&s.tape[s.tape.len() - 96_000 * 60..]);
    s.run(6.0, walk);
    let resting = lufs(s.run(12.0, walk));
    println!("{before} LUFS, resting {resting}");
    assert!(resting < before - 9.0 && resting > before - 40.0, "{before} LUFS, resting {resting}");
    assert!(s.director().resting());
    // Running on does not end it, a find does.
    let back = s.run(6.0, Mood { wonder: 1.0, motion: 1.0, ..walk });
    assert!(lufs(back) > before - 3.0, "{}", lufs(back));
}

#[test]
fn whatever_happens_ends_a_rest() {
    let walk = Mood { motion: 0.4, ..mood(Music::Explore) };
    let changes: [(Mood, Music); 5] = [
        (Mood { danger: 0.35, ..walk }, Music::Explore),
        (Mood { wonder: 1.0, ..walk }, Music::Explore),
        (Mood { peril: 0.8, ..walk }, Music::Explore),
        (mood(Music::Combat), Music::Combat),
        (Mood { scene: Music::Temple, ..walk }, Music::Temple),
    ];
    for (change, piece) in changes {
        let mut desk = Desk::new(&[Theme::Harbour]);
        assert!(desk.run(600.0, walk, |d| d.resting()));
        desk.run(5.0, walk, |_| false);
        // The layers of the mood are there at once and the rest within a bar, or within the time that a door takes.
        let start = desk.now;
        assert!(desk.run(6.0, change, |d| !d.resting() && d.playing() == Some(piece)), "{change:?}");
        assert!(desk.now - start < if piece == Music::Temple { 4.0 } else { 1.9 }, "{change:?}: {} s", desk.now - start);
    }
}
