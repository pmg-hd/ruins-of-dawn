//! Nobody can listen to a test, so these measure: harmony on paper, and level, silence and reactions in the sound itself.
use super::{
    band::Inst,
    pieces,
    score::{Layer, Piece},
};
use crate::{
    music::{
        Mood, Score, Shared, Sting,
        bank::{Bank, Home, Moment},
        player::Player,
    },
    types::Music,
};
use std::sync::{Arc, LazyLock};
use tono_core::dsp::{dbfs, loudness_lufs_gated, true_peak_oversampled};

const PLACES: [Music; 6] = [Music::Title, Music::Explore, Music::Temple, Music::Combat, Music::Boss, Music::Victory];

fn bank() -> Arc<Bank> {
    static BANK: LazyLock<Arc<Bank>> = LazyLock::new(|| Arc::new(crate::music::load().unwrap()));
    BANK.clone()
}

/// The score with everything loaded, and a tape of what it played.
struct Stage {
    score: Score,
    player: Player,
    tape: Vec<f32>,
    voices: usize,
}
impl Stage {
    fn new() -> Self {
        let shared = Arc::new(Shared::default());
        assert!(shared.bank.set(bank()).is_ok());
        assert!(Score(shared.clone()).ready());
        Self { score: Score(shared.clone()), player: Player::new(shared), tape: vec![], voices: 0 }
    }
    /// Plays on for some seconds and gives back that stretch.
    fn run(&mut self, secs: f32, mood: Mood) -> &[f32] {
        self.score.set_mood(mood);
        let start = self.tape.len();
        self.tape.resize(start + (secs * 48_000.0) as usize * 2, 0.0);
        for chunk in self.tape[start..].chunks_mut(960) {
            self.player.fill(chunk);
            self.voices = self.voices.max(self.player.voices());
        }
        &self.tape[start..]
    }
    fn piece(&self) -> Music {
        self.player.director().heading()
    }
}

fn mood(scene: Music) -> Mood {
    Mood { scene, danger: if matches!(scene, Music::Combat | Music::Boss) { 0.6 } else { 0.0 }, motion: 0.8, ..Mood::default() }
}
fn sides(x: &[f32]) -> [Vec<f32>; 2] {
    [0, 1].map(|c| x.iter().skip(c).step_by(2).copied().collect())
}
fn lufs(x: &[f32]) -> f32 {
    let [l, r] = sides(x);
    loudness_lufs_gated(&[&l, &r], 48_000)
}
fn rms(x: &[f32]) -> f32 {
    dbfs((x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt())
}

// ---------- On paper ----------

/// Plays the harmony, so its notes belong to the chord; the overlays over a pedal and the melodies are looser.
fn follows(l: &Layer) -> bool {
    l.cycle == 0 && !l.melody
}

#[test]
fn melodies_agree_with_the_harmony() {
    for p in pieces::all() {
        for l in p.layers.iter().filter(|l| l.melody) {
            let strong: Vec<_> = l.notes.iter().filter(|n| n.at % p.meter as f32 == 0.0 || n.len >= 1.9).collect();
            let fits = |n: &&&super::score::Note| p.chords.iter().any(|c| c.at <= n.at + 0.01 && c.at + c.len > n.at + 0.01 && c.contains(n.key));
            let share = strong.iter().filter(fits).count() as f32 / strong.len().max(1) as f32;
            assert!(share > 0.72, "{:?} {}: only {share:.2} of the strong notes are in the chord", p.music, l.name);
        }
    }
}

/// Beats on which two held notes of layers that sound together rub a semitone apart without being part of the chord.
fn clashes(p: &Piece) -> Vec<String> {
    let mut out = vec![];
    for beat in 0..p.beats_total() as u32 {
        let at = beat as f32 + 0.5;
        let chord = p.chords.iter().find(|c| c.at <= at && c.at + c.len > at).unwrap();
        let sounding = |l: &'_ Layer| -> Vec<(u8, &'static str)> {
            let at = if l.cycle > 0 { at % (l.cycle * p.meter) as f32 } else { at };
            let held = |n: &&super::score::Note| !n.inst.is_drum() && n.len >= 0.9 && n.at <= at && n.at + n.len.min(12.0) > at;
            l.notes.iter().filter(held).map(|n| (n.key, l.name)).collect()
        };
        let notes: Vec<_> = p.layers.iter().filter(|l| l.cycle == 0 || l.name == "voices").flat_map(sounding).collect();
        let pairs = notes.iter().enumerate().flat_map(|(i, a)| notes[i + 1..].iter().map(move |b| (a, b)));
        let rub = |(a, b): &(&(u8, _), &(u8, _))| matches!(a.0.abs_diff(b.0), 1 | 13) && !(chord.contains(a.0) && chord.contains(b.0));
        if let Some((a, b)) = pairs.into_iter().find(rub) {
            out.push(format!("{:?} bar {} beat {}: {} {} against {} {}", p.music, beat / p.meter + 1, beat % p.meter + 1, a.1, a.0, b.1, b.0));
        }
    }
    out
}

#[test]
fn layers_do_not_rub() {
    for p in pieces::all() {
        let found = clashes(&p);
        let share = found.len() as f32 / p.beats_total();
        println!("{:?}: {:.1}% of the beats {found:#?}", p.music, share * 100.0);
        assert!(share < 0.06);
    }
}

#[test]
fn accompaniment_plays_the_chords() {
    for p in pieces::all() {
        for l in p.layers.iter().filter(|l| follows(l)) {
            let tonal: Vec<_> = l.notes.iter().filter(|n| !n.inst.is_drum() && n.len >= 1.9 && n.inst != Inst::Bell).collect();
            let wrong = tonal.iter().filter(|n| !p.chords.iter().any(|c| c.at < n.at + n.len && c.at + c.len > n.at + 0.01 && c.contains(n.key))).count();
            assert!(wrong as f32 <= 0.12 * tonal.len() as f32, "{:?} {}: {wrong} of {}", p.music, l.name, tonal.len());
        }
    }
}

// ---------- The recordings ----------

#[test]
fn everything_is_recorded() {
    let bank = bank();
    for music in PLACES {
        let p = &bank.index.pieces[bank.piece(music).unwrap()];
        assert!(p.layers.len() <= crate::music::director::MAX_LAYERS);
    }
    for home in [Home::G, Home::Dm, Home::D, Home::Cm] {
        assert!((0..4).all(|step| bank.cue(Moment::Gem(step), home).is_some()));
    }
    for home in [Home::G, Home::Dm, Home::Cm] {
        for sting in [Sting::Checkpoint, Sting::EnemyDown, Sting::NarrowEscape, Sting::Death, Sting::Relic] {
            assert!(bank.cue(Moment::Sting(sting), home).is_some(), "{sting:?} in {home:?}");
        }
    }
    assert!(bank.blob.len() < 12_000_000, "{} bytes", bank.blob.len());
}

// ---------- The performance ----------

#[test]
fn silent_until_loaded_and_any_length() {
    let mut player = Player::new(Arc::new(Shared::default()));
    let mut out = [1.0; 700];
    player.fill(&mut out);
    assert!(out.iter().all(|&v| v == 0.0));

    let [mut a, mut b] = [Stage::new(), Stage::new()];
    a.score.set_mood(mood(Music::Title));
    b.score.set_mood(mood(Music::Title));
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
    assert_eq!(s.piece(), Music::Explore);
    // A lone enemy at the edge of sight comes and goes.
    for _ in 0..8 {
        s.run(0.15, Mood { danger: 0.5, ..mood(Music::Combat) });
        s.run(0.5, mood(Music::Explore));
        assert_eq!(s.piece(), Music::Explore);
    }
    s.run(0.4, mood(Music::Combat));
    assert_eq!(s.piece(), Music::Combat);
    s.run(1.5, mood(Music::Combat));
    assert_eq!(s.player.director().playing(), Some(Music::Combat), "the fight music is there within a bar");
    // Short pauses do not end it.
    for _ in 0..4 {
        s.run(2.0, mood(Music::Explore));
        assert_eq!(s.piece(), Music::Combat);
        s.run(0.5, mood(Music::Combat));
    }
    // And when it does end, nothing celebrates it.
    for _ in 0..28 {
        s.run(0.5, mood(Music::Explore));
        assert!(s.player.director().bridges.is_empty() || s.piece() == Music::Combat);
    }
    assert_eq!(s.player.director().playing(), Some(Music::Explore));
}

#[test]
fn doors_and_deaths() {
    let mut s = Stage::new();
    s.run(3.0, mood(Music::Explore));
    s.run(0.8, mood(Music::Temple));
    assert_eq!(s.piece(), Music::Explore, "a glimpse through the door is not a visit");
    s.run(4.0, mood(Music::Temple));
    assert_eq!(s.player.director().playing(), Some(Music::Temple));
    s.score.sting(Sting::Death);
    s.run(3.0, mood(Music::Temple));
    assert_eq!(s.player.director().playing(), None);
    s.run(3.5, mood(Music::Temple));
    assert_eq!(s.player.director().playing(), Some(Music::Temple));
}

#[test]
fn boss_changes_with_its_phase() {
    let mut s = Stage::new();
    s.run(4.0, mood(Music::Boss));
    for phase in 0..3 {
        s.run(5.0, Mood { phase, ..mood(Music::Boss) });
        assert_eq!(s.player.director().bar() / 16, phase as u32);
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
    let m = Mood { scene: Music::Boss, danger: 1.0, peril: 0.2, wounded: 0.4, motion: 0.6, wonder: 0.0, phase: 2, muffled: true };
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
    assert_eq!((s.piece(), s.player.director().playing()), (Music::Temple, None), "the fanfare is heard to its end");
    assert!(s.player.director().bridges.iter().all(|b| b.level == 1.0));
    s.run(4.0, mood(Music::Temple));
    assert_eq!(s.player.director().playing(), Some(Music::Temple));
}

/// Levels of the layers by name, for a mood that lasts.
fn levels(scene: Music, change: impl Fn(&mut Mood)) -> Vec<(String, f32)> {
    let mut s = Stage::new();
    let mut m = Mood { motion: 0.0, ..mood(scene) };
    change(&mut m);
    s.run(9.0, m);
    s.player.director().levels(&bank())
}

#[test]
fn every_axis_is_heard() {
    let level = |l: &[(String, f32)], name: &str| l.iter().filter(|l| l.0 == name).map(|l| l.1).fold(0.0, f32::max);
    let still = levels(Music::Explore, |_| {});
    let run = levels(Music::Explore, |m| m.motion = 1.0);
    let drop = levels(Music::Explore, |m| m.peril = 1.0);
    let hunted = levels(Music::Explore, |m| m.danger = 0.35);
    let hurt = levels(Music::Explore, |m| m.wounded = 0.9);
    let vista = levels(Music::Explore, |m| m.wonder = 1.0);
    for name in ["skins", "pulse", "dust", "run", "harp"] {
        assert!(level(&still, name) < 0.05 && level(&run, name) > 0.8, "{name}");
    }
    assert!(level(&still, "solo") > 0.9 && level(&run, "solo") < 0.1);
    for (mood, name) in [(&drop, "edge"), (&drop, "heart"), (&hunted, "hunted"), (&hurt, "ache"), (&vista, "glow"), (&vista, "voices")] {
        assert!(level(&still, name) < 0.02 && level(mood, name) > 0.8, "{name}");
    }
    let calm = levels(Music::Combat, |m| m.danger = 0.2);
    let wild = levels(Music::Combat, |m| m.danger = 1.0);
    let sum = |l: &[(String, f32)]| l.iter().map(|l| l.1).sum::<f32>();
    assert!(sum(&wild) > sum(&calm) + 4.0);
}

// ---------- Long renders ----------

fn save(name: &str, x: &[f32]) {
    let dir = std::env::var("MUSIC_OUT").unwrap_or_else(|_| std::env::temp_dir().to_string_lossy().into());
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
    std::fs::write(format!("{dir}/{name}.wav"), wav).unwrap();
}

fn describe(name: &str, x: &[f32]) {
    let [l, r] = sides(x);
    let peak = true_peak_oversampled(&l).max(true_peak_oversampled(&r));
    let dot = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(a, b)| (a * b) as f64).sum::<f64>();
    let correlation = dot(&l, &r) / (dot(&l, &l) * dot(&r, &r)).sqrt().max(1e-9);
    // Longest stretch under -60 dB.
    let quiet = x.chunks(960).map(|c| rms(c) < -60.0);
    let gap = quiet.fold((0, 0), |(run, most), q| if q { (run + 1, most.max(run + 1)) } else { (0, most) }).1;
    println!("{name:<24} {:>6.1} LUFS  {:>5.1} dBTP  correlation {correlation:>5.2}  longest gap {:.2} s", lufs(x), dbfs(peak), gap as f32 / 100.0);
}

#[test]
#[ignore = "writes one file per piece and mood"]
fn render_pieces() {
    let moods: [(&str, Music, Mood); 17] = {
        use Music::*;
        let m = Mood::default();
        [
            ("title", Title, m),
            ("explore_still", Explore, m),
            ("explore_walk", Explore, Mood { motion: 0.45, ..m }),
            ("explore_run", Explore, Mood { motion: 1.0, ..m }),
            ("explore_peril", Explore, Mood { motion: 0.4, peril: 0.9, ..m }),
            ("explore_hunted", Explore, Mood { motion: 0.5, danger: 0.35, ..m }),
            ("explore_wounded", Explore, Mood { motion: 0.4, wounded: 0.9, ..m }),
            ("explore_wonder", Explore, Mood { motion: 0.3, wonder: 1.0, ..m }),
            ("temple_still", Temple, m),
            ("temple_run", Temple, Mood { motion: 1.0, ..m }),
            ("combat_low", Combat, Mood { danger: 0.3, ..m }),
            ("combat_full", Combat, Mood { danger: 1.0, ..m }),
            ("combat_wounded", Combat, Mood { danger: 0.7, wounded: 0.95, ..m }),
            ("boss_0", Boss, Mood { danger: 0.8, ..m }),
            ("boss_1", Boss, Mood { danger: 0.8, phase: 1, ..m }),
            ("boss_2", Boss, Mood { danger: 0.8, phase: 2, ..m }),
            ("victory", Victory, m),
        ]
    };
    for (name, scene, m) in moods {
        let mut s = Stage::new();
        s.run(if scene == Music::Title || scene == Music::Victory { 100.0 } else { 64.0 }, Mood { scene, ..m });
        describe(name, &s.tape);
        save(name, &s.tape);
    }
}

#[test]
#[ignore = "writes every cue"]
fn render_stings() {
    for scene in [Music::Explore, Music::Temple, Music::Title, Music::Boss] {
        for sting in Sting::ALL {
            let mut s = Stage::new();
            s.run(4.0, mood(scene));
            s.score.sting(sting);
            s.run(8.0, mood(scene));
            let name = format!("sting_{scene:?}_{sting:?}").to_lowercase();
            describe(&name, &s.tape[4 * 96_000..7 * 96_000]);
            save(&name, &s.tape);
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
    let start = busy();
    let bank = crate::music::load().unwrap();
    println!("loading: {:.0} ms, {:.1} MB of recordings", (busy() - start) * 1e3, bank.blob.len() as f32 / 1e6);
    println!("player: {} KB", size_of::<Player>() / 1024 + Player::MEMORY / 1024);
    for (scene, danger) in [(Music::Explore, 0.0), (Music::Temple, 0.0), (Music::Combat, 1.0), (Music::Boss, 1.0)] {
        let mut s = Stage::new();
        s.run(6.0, Mood { danger, motion: 1.0, ..mood(scene) });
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

/// A short session, from the title to the relic.
#[test]
#[ignore = "writes the demo"]
fn render_demo() {
    use Music::{Boss, Combat, Explore, Temple, Title, Victory};
    let calm = Mood { scene: Explore, ..Mood::default() };
    let fight = Mood { scene: Combat, danger: 0.45, motion: 0.8, ..Mood::default() };
    let boss = Mood { scene: Boss, danger: 0.8, motion: 0.8, ..Mood::default() };
    let steps: &[(f32, &str, Mood, Option<Sting>)] = &[
        (6.0, "title screen", Mood { scene: Title, ..Mood::default() }, None),
        (6.0, "exploring, standing still", calm, None),
        (7.0, "exploring, running", Mood { motion: 1.0, ..calm }, None),
        (0.6, "two gems", Mood { motion: 1.0, ..calm }, Some(Sting::Gem)),
        (1.4, "", Mood { motion: 1.0, ..calm }, Some(Sting::Gem)),
        (5.0, "climbing over a long drop", Mood { motion: 0.35, peril: 0.9, ..calm }, None),
        (2.0, "narrow escape", Mood { motion: 0.35, peril: 0.3, ..calm }, Some(Sting::NarrowEscape)),
        (5.5, "a secret", Mood { motion: 0.1, wonder: 1.0, ..calm }, Some(Sting::Secret)),
        (5.0, "being hunted", Mood { motion: 0.5, danger: 0.4, ..calm }, None),
        (4.5, "the fight begins", fight, None),
        (3.5, "an enemy falls, more arrive", Mood { danger: 1.0, ..fight }, Some(Sting::EnemyDown)),
        (4.5, "badly wounded", Mood { danger: 0.8, wounded: 0.95, ..fight }, None),
        (7.5, "the fight is won, back to calm", Mood { motion: 0.3, ..calm }, Some(Sting::FightWon)),
        (6.0, "into the temple", Mood { scene: Temple, motion: 0.3, ..calm }, None),
        (5.0, "a puzzle is solved", Mood { scene: Temple, motion: 0.8, wonder: 0.8, ..calm }, Some(Sting::PuzzleSolved)),
        (6.0, "the guardian wakes", boss, None),
        (5.0, "second phase", Mood { phase: 1, ..boss }, Some(Sting::BossPhase)),
        (5.5, "last phase", Mood { phase: 2, danger: 1.0, ..boss }, Some(Sting::BossPhase)),
        (7.5, "the relic", Mood { scene: Victory, ..Mood::default() }, Some(Sting::Relic)),
    ];
    let mut s = Stage::new();
    let mut notes = String::new();
    for &(secs, what, mood, sting) in steps {
        let at = s.tape.len() / 96_000;
        if !what.is_empty() {
            notes += &format!("{}:{:02}  {what}\n", at / 60, at % 60);
        }
        sting.into_iter().for_each(|sting| s.score.sting(sting));
        s.run(secs, mood);
    }
    describe("demo", &s.tape);
    save("demo", &s.tape);
    let dir = std::env::var("MUSIC_OUT").unwrap_or_else(|_| std::env::temp_dir().to_string_lossy().into());
    std::fs::write(format!("{dir}/demo.txt"), notes).unwrap();
}
