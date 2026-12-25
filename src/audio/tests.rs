use super::{
    bank::Bank,
    dsp::{BLOCK, RATE, SILENCE},
    sample::Sample,
    score::Song,
    sfx::Cue,
    *,
};
use std::sync::OnceLock;

const TRACKS: [Music; 6] = [Music::Title, Music::Explore, Music::Temple, Music::Combat, Music::Boss, Music::Victory];

/// The complete bank, built once for all tests.
pub(super) fn bank() -> Arc<Bank> {
    static BANK: OnceLock<Arc<Bank>> = OnceLock::new();
    BANK.get_or_init(Bank::complete).clone()
}

fn play(take: Take) -> Vec<f32> {
    render_with(bank(), &take)
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt()
}
fn decibels(x: f32) -> f32 {
    20.0 * x.max(1e-9).log10()
}

/// Reads a sample from start to end (or two turns of a loop), left channel.
fn unroll(s: &Sample) -> Vec<f32> {
    let (mut pos, mut out) = (sample::Playhead::START, vec![]);
    while out.len() < 2 * s.frames() + BLOCK {
        let mut block = SILENCE;
        let more = s.read(&mut pos, 1.0, &mut block);
        out.extend(block.iter().map(|f| f[0]));
        if !more {
            break;
        }
    }
    out
}

fn assert_clean(x: &[f32], what: &str) {
    assert!(x.iter().all(|v| v.is_finite()), "{what}: not a number");
    let peak = x.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    assert!(peak <= dsp::CEILING + 1e-4, "{what}: clips at {peak}");
}

#[test]
fn every_effect_is_audible_and_short() {
    let bank = bank();
    for cue in Cue::all() {
        let variants = bank.cue(cue).expect("complete bank");
        assert_eq!(variants.len(), recorded::takes(cue).map_or(cue.mix().variants as usize, |t| t.len()));
        for s in variants {
            assert!(s.seconds() > 0.015 && s.seconds() < 4.0, "{cue:?} lasts {} s", s.seconds());
            let x = unroll(s);
            assert!(x.iter().all(|v| v.is_finite()), "{cue:?}");
            let level = decibels(sample::loudness(&x) * cue.mix().gain);
            assert!((-48.0..-8.0).contains(&level), "{cue:?} plays at {level} dB");
            // Starts and ends at rest, so it can never click.
            assert!(x[0].abs() < 0.02 && x[s.frames() - 1].abs() < 0.02, "{cue:?} is cut");
        }
    }
}

#[test]
fn effects_reach_the_output_and_differ() {
    // One effect every two seconds would be slow to render: compare the raw samples by spectrum-free fingerprint instead.
    let bank = bank();
    let print = |s: Sfx| -> Vec<f32> {
        let x = unroll(&bank.cue(Cue::Game(s)).expect("complete bank")[0]);
        x.chunks(x.len() / 8)
            .map(|c| c.windows(2).filter(|w| w[0] * w[1] < 0.0).count() as f32 / c.len() as f32)
            .chain([x.len() as f32 / RATE])
            .collect()
    };
    let prints: Vec<_> = sfx::ALL.iter().map(|&s| print(s)).collect();
    for i in 0..prints.len() {
        for j in 0..i {
            let far: f32 = prints[i].iter().zip(&prints[j]).map(|(a, b)| (a - b).abs()).sum();
            assert!(far > 0.01, "{:?} sounds like {:?}", sfx::ALL[i], sfx::ALL[j]);
        }
    }
    let take = |sounds| Take { seconds: 0.8, sfx_volume: 1.0, sounds, ..Default::default() };
    let heard = rms(&play(take(vec![(0.5, Sfx::Shot, Vec3::Z)])));
    let nothing = rms(&play(take(vec![])));
    assert!(heard > nothing * 4.0, "a shot must stand out from the wind: {heard} vs {nothing}");
}

#[test]
fn tracks_have_sensible_levels() {
    for m in TRACKS {
        let song = themes::compose(m);
        let window = 3.0 / song.beat_secs();
        let levels: Vec<f32> = [0.3, 0.55, 0.85]
            .map(|k| Take { seconds: 4.0, music: m, from_beat: song.beats * k - window, music_volume: 1.0, ..Default::default() })
            .map(|t| {
                let x = play(t);
                assert_clean(&x, &format!("{m:?}"));
                decibels(rms(&x[RATE as usize * 2..]))
            })
            .to_vec();
        let mean = levels.iter().sum::<f32>() / 3.0;
        let expected = if matches!(m, Music::Combat | Music::Boss) { -21.0..-13.0 } else { -30.0..-18.0 };
        assert!(expected.contains(&mean), "{m:?}: {levels:?} dB");
    }
}

#[test]
fn loops_have_no_seam() {
    for m in TRACKS {
        let song = themes::compose(m);
        let lead_in = 2.0 / song.beat_secs();
        let x = play(Take { seconds: 4.0, music: m, from_beat: song.beats - lead_in, music_volume: 1.0, ..Default::default() });
        let mono: Vec<f32> = x.as_chunks::<2>().0.iter().map(|f| f[0] + f[1]).collect();
        // A cut voice shows up as a jump in the slope, far above anything else around it.
        let bend: Vec<f32> = mono.windows(3).map(|w| (w[0] - 2.0 * w[1] + w[2]).abs()).collect();
        let seam = (2.0 * RATE) as usize;
        let peak = |a: usize, b: usize| bend[a..b].iter().fold(0.0f32, |m, v| m.max(*v));
        let (at, around) = (peak(seam - 480, seam + 960), peak(seam - 48_000, seam - 480).max(peak(seam + 960, seam + 48_000)));
        assert!(at < around * 2.0 + 0.01, "{m:?}: click at the loop, {at} vs {around}");
        let half = RATE as usize / 2;
        let (before, after) = (rms(&mono[seam - half..seam]), rms(&mono[seam..seam + half]));
        assert!(after > before * 0.1, "{m:?}: the music drops out at the loop");
    }
}

#[test]
fn sustained_samples_wrap_smoothly() {
    let bank = bank();
    for t in instruments::TIMBRES {
        for s in bank.timbre(t).expect("complete bank").iter().filter(|s| s.is_looped()) {
            let x = unroll(s);
            let step = |i: usize| (x[i + 1] - x[i]).abs();
            let usual = (0..s.frames() - 1).map(step).fold(0.0, f32::max);
            assert!(step(s.frames() - 1) <= usual * 1.01, "{t:?} clicks when it loops");
        }
    }
}

/// Strength of one frequency in `x`.
fn tone(x: &[f32], hz: f32) -> f32 {
    let (mut c, mut s) = (0.0f64, 0.0f64);
    for (i, v) in x.iter().enumerate() {
        let a = std::f64::consts::TAU * hz as f64 * i as f64 / RATE as f64;
        c += *v as f64 * a.cos();
        s += *v as f64 * a.sin();
    }
    c.hypot(s) as f32
}

#[test]
fn instruments_are_in_tune() {
    let bank = bank();
    for t in instruments::TIMBRES.into_iter().filter(|t| !t.is_drum()) {
        for (sample, &key) in bank.timbre(t).expect("complete bank").iter().zip(t.zones()) {
            assert!((sample.hz / dsp::key_hz(key as f32) - 1.0).abs() < 0.01, "{t:?} {key}");
            let mut x = unroll(sample);
            x.truncate(RATE as usize / 2);
            let at = |c: f32| tone(&x, sample.hz * dsp::cents(c));
            assert!(at(0.0) > at(60.0).max(at(-60.0)) * 1.1, "{t:?} {key} is off pitch");
        }
    }
}

fn is_strong(song: &Song, n: &score::Note) -> bool {
    let beat = n.at % song.meter as f32;
    beat < 0.01 || song.meter == 4 && (beat - 2.0).abs() < 0.01
}

#[test]
fn melodies_agree_with_the_harmony() {
    for m in TRACKS {
        let song = themes::compose(m);
        assert!(!song.melody.is_empty(), "{m:?} has no melody");
        for n in &song.melody {
            let chord = song.chord_at(n.at).expect("a chord under every note");
            if is_strong(&song, n) || n.len >= 1.5 {
                assert!(chord.contains(n.key), "{m:?}: key {} at beat {} is foreign to {:?}", n.key, n.at, chord);
            }
        }
        for n in &song.notes {
            assert!(n.at >= 0.0 && n.at < song.beats && n.len > 0.0 && (0.0..=1.0).contains(&n.vel), "{m:?}: {n:?}");
        }
    }
}

/// `1. 2 3 - | 5. 3 2 -`, in major or minor.
#[test]
fn the_dawn_motif_is_in_every_theme() {
    let shapes = [[2, 2, 3, -3, -2], [2, 1, 4, -4, -1]];
    for m in TRACKS {
        let keys: Vec<i32> = themes::compose(m).melody.iter().map(|n| n.key as i32).collect();
        let steps: Vec<i32> = keys.windows(2).map(|w| w[1] - w[0]).collect();
        assert!(steps.windows(5).any(|w| shapes.iter().any(|s| s == w)), "{m:?} lost the motif");
    }
}

#[test]
fn tracks_change_on_the_beat_and_fights_linger() {
    let bank = bank();
    let mut o = music::Orchestra::new();
    let mut buses = music::Buses { dry: SILENCE, hall: SILENCE, chorus: SILENCE };
    let mut until = |o: &mut music::Orchestra, goal: Music| -> f32 {
        o.request(goal);
        let blocks = (0..(12.0 * RATE) as usize / BLOCK).take_while(|_| {
            o.run(&bank, &mut buses);
            o.playing() != goal
        });
        (blocks.count() * BLOCK) as f32 / RATE
    };
    assert!(until(&mut o, Music::Explore) < 0.01, "music starts at once from silence");
    let beat = themes::compose(Music::Explore).beat_secs();
    let entry = until(&mut o, Music::Combat);
    assert!(entry <= beat + 0.01, "combat took {entry} s to enter");
    let exit = until(&mut o, Music::Explore);
    let bar = 4.0 * themes::compose(Music::Combat).beat_secs();
    assert!((2.4..2.6 + bar).contains(&exit), "combat left after {exit} s");
}

#[test]
fn sounds_have_a_place() {
    let side = |x: f32, z: f32| {
        let take =
            Take { seconds: 0.8, sfx_volume: 1.0, sounds: vec![(0.5, Sfx::ShotHit, vec3(x, 0.0, z))], ..Default::default() };
        let y = &play(take)[RATE as usize..];
        let channel = |c: usize| rms(&y.iter().skip(c).step_by(2).copied().collect::<Vec<_>>());
        (channel(0), channel(1))
    };
    let (l, r) = side(6.0, 1.0);
    assert!(r > l * 1.5, "right: {l} {r}");
    let (l, r) = side(-6.0, 1.0);
    assert!(l > r * 1.5, "left: {l} {r}");
    let (near, far) = (side(0.0, 4.0).0, side(0.0, 45.0).0);
    assert!(near > far * 3.0, "distance: {near} {far}");
}

#[test]
fn a_new_line_cuts_off_the_previous_one() {
    static HUM: std::sync::LazyLock<Vec<f32>> =
        std::sync::LazyLock::new(|| (0..48_000).map(|i| (i as f32 * 0.03).sin() * 0.3).collect());
    let bank = bank();
    let mut shots = shots::Shots::new();
    let line = Line { pcm: &HUM, rate: 1.0, gain: 1.0 };
    let level = |shots: &mut shots::Shots| {
        let (mut dry, mut space) = (SILENCE, SILENCE);
        shots.run(&bank, &mut dry, &mut space);
        rms(dry.as_flattened())
    };
    shots.say(line, Vec3::Z);
    assert!((0..20).map(|_| level(&mut shots)).fold(0.0, f32::max) > 0.05);
    shots.say(line, Vec3::Z);
    level(&mut shots);
    assert_eq!(shots.active(), 1);
}

#[test]
fn big_hits_make_room_in_the_music() {
    let take =
        |sounds| Take { seconds: 1.2, music: Music::Combat, music_volume: 1.0, sfx_volume: 0.0, sounds, ..Default::default() };
    let level = |x: Vec<f32>| rms(&x[(0.35 * RATE) as usize * 2..(0.7 * RATE) as usize * 2]);
    let (open, ducked) = (level(play(take(vec![]))), level(play(take(vec![(0.2, Sfx::BossSlam, Vec3::Z)]))));
    assert!(ducked < open * 0.6, "{ducked} vs {open}");
}

#[test]
fn a_busy_moment_stays_clean_and_repeatable() {
    let sounds: Vec<_> =
        (0..60).map(|i| (0.3 + i as f32 * 0.03, sfx::ALL[i % sfx::ALL.len()], vec3((i % 7) as f32 - 3.0, 0.0, 3.0))).collect();
    let take = Take {
        seconds: 3.0,
        music: Music::Boss,
        sounds,
        changes: vec![(1.5, Music::Explore)],
        music_volume: 1.0,
        sfx_volume: 1.0,
        ..Default::default()
    };
    let x = play(take.clone());
    assert_clean(&x, "busy");
    assert!(x == play(take), "same input, different output");
}

#[test]
fn volume_zero_is_silence() {
    let x = play(Take { seconds: 0.5, music: Music::Title, sounds: vec![(0.1, Sfx::Shot, Vec3::Z)], ..Default::default() });
    assert!(rms(&x) < 1e-6);
}

#[test]
fn survives_without_a_device() {
    let mut a = Audio::new(None);
    a.volumes(1.0, 1.0);
    a.score(Mood { scene: Music::Boss, ..Default::default() }, &[Sting::Death]);
    a.set_listener(Vec3::ZERO, Vec3::X);
    a.play(Sfx::Shot, Vec3::NAN);
    a.suspend(true);
    a.suspend(false);
    a.update(0.016);
}

/// Processor seconds used by this thread; unlike the wall clock it ignores whatever else the machine is doing.
fn cpu_seconds() -> Option<f64> {
    let stat = std::fs::read_to_string("/proc/thread-self/schedstat").ok()?;
    stat.split_whitespace().next()?.parse::<f64>().ok().map(|ns| ns * 1e-9)
}

#[test]
fn costs_far_less_than_real_time() {
    let bank = bank();
    let sounds: Vec<_> = (0..80).map(|i| (i as f32 * 0.05, sfx::ALL[i % sfx::ALL.len()], Vec3::Z * 4.0)).collect();
    let take = Take {
        seconds: 4.0,
        music: Music::Boss,
        from_beat: 90.0,
        sounds,
        music_volume: 1.0,
        sfx_volume: 1.0,
        ..Default::default()
    };
    let Some(start) = cpu_seconds() else { return };
    render_with(bank.clone(), &take);
    let load = (cpu_seconds().unwrap_or(start) - start) / take.seconds as f64;
    println!("busy boss fight: {:.1} % of one core; bank: {:.1} MB", load * 100.0, bank.bytes() as f32 / 1e6);
    assert!(load < 0.5, "{load}");
}
