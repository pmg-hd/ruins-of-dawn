//! Tools to hear, see and measure the score. They write into `MUSIC_OUT`, and do only the levels in `MUSIC_THEME` if it is set.
//!
//! `tools/score_look.py` turns what they write into pictures and numbers.
use super::{
    Part,
    check::{lufs, mood, rms, sides},
    name, parts_asked_for,
    stage::{Stage, bank},
    written,
};
use crate::{
    music::{
        Mood, Sting,
        bank::{Bank, Index},
        player::Player,
    },
    types::Music,
};
use std::sync::Arc;
use tono_core::dsp::{dbfs, true_peak_oversampled};

fn folder() -> String {
    std::env::var("MUSIC_OUT").unwrap_or_else(|_| std::env::temp_dir().to_string_lossy().into())
}

fn save(name: &str, x: &[f32]) {
    let mut wav = Vec::with_capacity(44 + x.len() * 2);
    let bytes = x.len() as u32 * 2;
    wav.extend(b"RIFF");
    wav.extend((36 + bytes).to_le_bytes());
    wav.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
    wav.extend(48_000u32.to_le_bytes());
    wav.extend((48_000u32 * 4).to_le_bytes());
    wav.extend(b"\x04\0\x10\0data");
    wav.extend(bytes.to_le_bytes());
    wav.extend(x.iter().flat_map(|v| ((v * 32_767.0) as i16).to_le_bytes()));
    std::fs::write(format!("{}/{name}.wav", folder()), wav).unwrap();
}

fn describe(name: &str, x: &[f32]) {
    let [l, r] = sides(x);
    let peak = true_peak_oversampled(&l).max(true_peak_oversampled(&r));
    let dot = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(a, b)| (a * b) as f64).sum::<f64>();
    let correlation = dot(&l, &r) / (dot(&l, &l) * dot(&r, &r)).sqrt().max(1e-9);
    // Longest stretch under -60 dB.
    let quiet = x.chunks(960).map(|c| rms(c) < -60.0);
    let gap = quiet.fold((0, 0), |(run, most), q| if q { (run + 1, most.max(run + 1)) } else { (0, most) }).1;
    println!("{name:<30} {:>6.1} LUFS  {:>5.1} dBTP  correlation {correlation:>5.2}  longest gap {:.2} s", lufs(x), dbfs(peak), gap as f32 / 100.0);
}

/// The parts that were asked for and have recordings.
fn recorded() -> Vec<Part> {
    parts_asked_for().into_iter().filter(|p| bank(*p).is_some()).collect()
}

/// The recordings with only the melody of every piece, or with everything else.
fn stem(part: Part, melody: bool) -> Arc<Bank> {
    let bank = bank(part).expect("recordings");
    let mut index: Index = serde_json::from_slice(&serde_json::to_vec(&bank.index).unwrap()).unwrap();
    for (p, w) in index.pieces.iter_mut().zip(written(part).0) {
        for (l, _) in p.layers.iter_mut().zip(&w.layers).filter(|(_, w)| w.melody != melody) {
            l.cells.iter_mut().for_each(|c| *c = None);
        }
    }
    Arc::new(Bank { index, blob: bank.blob.clone() })
}

#[test]
#[ignore = "writes one file per piece and mood"]
fn render_pieces() {
    use Music::{Boss, Combat, Explore, Temple, Title, Victory};
    let m = Mood::default();
    let (walk, fight) = (Mood { motion: 0.5, ..m }, Mood { danger: 0.6, motion: 0.8, ..m });
    let shared = [
        ("title", Title, m),
        ("boss_0", Boss, Mood { danger: 0.8, ..m }),
        ("boss_1", Boss, Mood { danger: 0.8, phase: 1, ..m }),
        ("boss_2", Boss, Mood { danger: 0.8, phase: 2, ..m }),
        ("victory", Victory, m),
    ];
    let of_level = [
        ("explore_still", Explore, m),
        ("explore_walk", Explore, walk),
        ("explore_run", Explore, Mood { motion: 1.0, ..m }),
        ("explore_peril", Explore, Mood { motion: 0.4, peril: 0.9, ..m }),
        ("explore_hunted", Explore, Mood { motion: 0.5, danger: 0.35, ..m }),
        ("explore_wounded", Explore, Mood { motion: 0.4, wounded: 0.9, ..m }),
        ("explore_wonder", Explore, Mood { motion: 0.3, wonder: 1.0, ..m }),
        ("temple_still", Temple, m),
        ("temple_walk", Temple, walk),
        ("temple_run", Temple, Mood { motion: 1.0, ..m }),
        ("combat_low", Combat, Mood { danger: 0.3, ..fight }),
        ("combat_mid", Combat, fight),
        ("combat_full", Combat, Mood { danger: 1.0, ..fight }),
        ("combat_wounded", Combat, Mood { danger: 0.7, wounded: 0.95, ..fight }),
    ];
    for part in recorded() {
        let theme = part.unwrap_or_default();
        let own = bank(part).unwrap();
        let has = |music| own.index.pieces.iter().find(|p| p.music == music);
        // One whole round, and no more than four minutes.
        let length = |music| {
            let p = has(music).expect("a piece");
            let bars = p.loops.iter().map(|l| l.1).max().unwrap_or(0);
            (p.bar() as f32 / crate::music::bank::TICKS as f32 * bars as f32).min(240.0)
        };
        let moods = if part.is_some() { &shared[1..4] } else { &shared[..] }.iter().chain(if part.is_some() { &of_level[..] } else { &[] });
        for &(what, scene, m) in moods.filter(|m| has(m.1).is_some()) {
            let mut s = Stage::new();
            let whole = matches!(what, "explore_walk" | "temple_walk" | "combat_mid" | "title" | "victory");
            s.run(if whole { length(scene) } else { 40.0 }, Mood { theme, scene, ..m });
            let file = format!("{}_{what}", name(part));
            describe(&file, &s.tape);
            save(&file, &s.tape);
        }
        // The melody and its company apart, to measure how well it stands out.
        for (what, scene, m) in of_level.into_iter().filter(|m| part.is_some() && matches!(m.0, "explore_walk" | "temple_walk" | "combat_mid")) {
            for (kind, melody) in [("tune", true), ("band", false)] {
                let mut s = Stage::with(bank(None).unwrap(), vec![(theme, stem(part, melody))]);
                s.run(length(scene), Mood { theme, scene, ..m });
                save(&format!("{}_{what}.{kind}", name(part)), &s.tape);
            }
        }
    }
}

#[test]
#[ignore = "writes every cue"]
fn render_stings() {
    for part in recorded() {
        let scenes = if part.is_some() { [Music::Explore, Music::Temple, Music::Combat] } else { [Music::Title, Music::Boss, Music::Victory] };
        for scene in scenes {
            for sting in Sting::ALL {
                let mut s = Stage::new();
                let mood = Mood { theme: part.unwrap_or_default(), ..mood(scene) };
                s.run(4.0, mood);
                s.score.sting(sting);
                s.run(8.0, mood);
                let file = format!("{}_sting_{scene:?}_{sting:?}", name(part)).to_lowercase();
                describe(&file, &s.tape[4 * 96_000..7 * 96_000]);
                save(&file, &s.tape);
            }
        }
    }
}

/// Processor time of this thread, which other programs do not disturb.
fn busy() -> f64 {
    let read = std::fs::read_to_string("/proc/thread-self/schedstat").unwrap_or_default();
    read.split(' ').next().and_then(|n| n.parse::<f64>().ok()).unwrap_or(0.0) / 1e9
}

#[test]
#[ignore = "measures the callback, on Linux"]
fn cost() {
    println!("player: {} KB", size_of::<Player>() / 1024 + Player::MEMORY / 1024);
    for part in recorded() {
        let start = busy();
        let bank = crate::music::keeper::load(part).unwrap();
        println!("{}: loading {:.0} ms, {:.1} MB of recordings", name(part), (busy() - start) * 1e3, bank.blob.len() as f32 / 1e6);
        for (scene, danger) in [(Music::Explore, 0.0), (Music::Temple, 0.0), (Music::Combat, 1.0), (Music::Boss, 1.0)] {
            if !bank.index.pieces.iter().any(|p| p.music == scene) {
                continue;
            }
            let mut s = Stage::new();
            s.run(6.0, Mood { theme: part.unwrap_or_default(), danger, motion: 1.0, ..mood(scene) });
            let mut chunk = [0.0; 1024];
            let start = busy();
            let mut calls: Vec<f64> = (0..60 * 48_000 / 512)
                .map(|_| {
                    let t = std::time::Instant::now();
                    s.player.fill(&mut chunk);
                    t.elapsed().as_secs_f64() * 1e3
                })
                .collect();
            calls.sort_by(f64::total_cmp);
            let slow = calls[calls.len() * 99 / 100];
            println!("{scene:?}: {:.2}% of a core, 99 of 100 calls under {slow:.2} ms of 10.7, {} voices", (busy() - start) / 60.0 * 100.0, s.voices);
        }
    }
}

/// A minute and a half in each level: everything that the music can answer to.
#[test]
#[ignore = "writes the demos"]
fn render_demo() {
    use Music::{Combat, Explore, Temple};
    for theme in recorded().into_iter().flatten() {
        let calm = Mood { theme, scene: Explore, ..Mood::default() };
        let fight = Mood { scene: Combat, danger: 0.45, motion: 0.8, ..calm };
        let steps: &[(f32, &str, Mood, Option<Sting>)] = &[
            (12.0, "standing still", calm, None),
            (14.0, "running", Mood { motion: 1.0, ..calm }, None),
            (0.6, "two gems", Mood { motion: 1.0, ..calm }, Some(Sting::Gem)),
            (2.4, "", Mood { motion: 1.0, ..calm }, Some(Sting::Gem)),
            (8.0, "climbing over a long drop", Mood { motion: 0.35, peril: 0.9, ..calm }, None),
            (3.0, "narrow escape", Mood { motion: 0.35, peril: 0.3, ..calm }, Some(Sting::NarrowEscape)),
            (7.0, "being hunted", Mood { motion: 0.5, danger: 0.4, ..calm }, None),
            (6.0, "the fight begins", fight, None),
            (6.0, "more arrive", Mood { danger: 1.0, ..fight }, None),
            (4.0, "badly wounded", Mood { danger: 0.8, wounded: 0.95, ..fight }, None),
            (9.0, "the last one falls, a secret", Mood { motion: 0.1, wonder: 1.0, ..calm }, Some(Sting::Secret)),
            (10.0, "indoors", Mood { scene: Temple, motion: 0.5, ..calm }, None),
            (8.0, "calm again", Mood { motion: 0.5, ..calm }, None),
        ];
        let (mut s, mut notes) = (Stage::new(), String::new());
        for &(secs, what, mood, sting) in steps {
            let at = s.tape.len() / 96_000;
            if !what.is_empty() {
                notes += &format!("{}:{:02}  {what}\n", at / 60, at % 60);
            }
            sting.into_iter().for_each(|sting| s.score.sting(sting));
            s.run(secs, mood);
        }
        let file = format!("{}_demo", theme.name());
        describe(&file, &s.tape);
        save(&file, &s.tape);
        std::fs::write(format!("{}/{file}.txt", folder()), notes).unwrap();
    }
}

/// Every note of every piece as a table. Needs no recordings.
#[test]
#[ignore = "writes the piano rolls"]
fn write_rolls() {
    for part in parts_asked_for() {
        for p in written(part).0 {
            let mut out = format!("piece\t{}\t{:?}\t{}\t{}\t{}\n", name(part), p.music, p.bpm, p.meter, p.bars);
            p.sections.iter().for_each(|(name, from, bars)| out += &format!("section\t{name}\t{from}\t{bars}\n"));
            for c in &p.chords {
                out += &format!("chord\t{}\t{}\t{}\n", c.at, c.len, c.tones.iter().map(u8::to_string).collect::<Vec<_>>().join(","));
            }
            for l in p.layers.iter().filter(|l| l.twin.is_none()) {
                out += &format!("layer\t{}\t{}\t{}\n", l.name, l.cycle, if l.melody { "melody" } else { "" });
                for n in &l.notes {
                    out += &format!("note\t{}\t{}\t{}\t{}\t{:?}\t{}\n", n.at, n.len, n.key, n.vel, n.inst, n.inst.is_drum());
                }
            }
            let file = format!("{}_{:?}.roll.tsv", name(part), p.music).to_lowercase();
            std::fs::write(format!("{}/{file}", folder()), out).unwrap();
        }
    }
}
