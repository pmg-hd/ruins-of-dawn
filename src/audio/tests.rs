use super::{
    bank::Bank,
    dsp::{BLOCK, RATE, SILENCE},
    sample::Sample,
    sfx::Cue,
    *,
};
use std::sync::OnceLock;

const FIGHT: Mood = Mood {
    theme: music::Theme::Harbour,
    scene: Music::Boss,
    danger: 1.0,
    peril: 0.0,
    wounded: 0.0,
    motion: 1.0,
    wonder: 0.0,
    phase: 0,
    muffled: false,
};

/// The complete bank, built once for all tests.
pub(super) fn bank() -> Arc<Bank> {
    static BANK: OnceLock<Arc<Bank>> = OnceLock::new();
    BANK.get_or_init(|| {
        let bank = Bank::default();
        bank.fill();
        Arc::new(bank)
    })
    .clone()
}

fn play(take: Take) -> Vec<f32> {
    render(bank(), &take)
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
        |sounds| Take { seconds: 6.0, mood: FIGHT, music_volume: 1.0, sfx_volume: 0.0, sounds, ..Default::default() };
    let level = |x: Vec<f32>| rms(&x[(5.15 * RATE) as usize * 2..(5.5 * RATE) as usize * 2]);
    let (open, ducked) = (level(play(take(vec![]))), level(play(take(vec![(5.0, Sfx::BossSlam, Vec3::Z)]))));
    assert!(ducked < open * 0.6, "{ducked} vs {open}");
}

#[test]
fn a_busy_moment_stays_clean_and_repeatable() {
    let sounds: Vec<_> =
        (0..60).map(|i| (0.3 + i as f32 * 0.03, sfx::ALL[i % sfx::ALL.len()], vec3((i % 7) as f32 - 3.0, 0.0, 3.0))).collect();
    let take = Take {
        seconds: 3.0,
        mood: FIGHT,
        sounds,
        moods: vec![(1.5, Mood { theme: music::Theme::Harbour, scene: Music::Explore, ..Default::default() })],
        music_volume: 1.0,
        sfx_volume: 1.0,
        ..Default::default()
    };
    let x = play(take.clone());
    assert_clean(&x, "busy");
    assert!(x == play(take), "same input, different output");
}

#[test]
fn the_score_reaches_the_output() {
    for (scene, danger, expected) in [(Music::Title, 0.0, -34.0..-12.0), (Music::Explore, 0.0, -34.0..-14.0), (Music::Boss, 1.0, -26.0..-8.0)] {
        let mood = Mood { theme: music::Theme::Harbour, scene, danger, ..Default::default() };
        let x = play(Take { seconds: 12.0, mood, music_volume: 1.0, ..Default::default() });
        assert_clean(&x, &format!("{scene:?}"));
        let level = decibels(rms(&x[x.len() / 2..]));
        assert!(expected.contains(&level), "{scene:?} plays at {level} dB");
    }
}

#[test]
fn volume_zero_is_silence() {
    let x = play(Take { seconds: 0.5, mood: FIGHT, sounds: vec![(0.1, Sfx::Shot, Vec3::Z)], ..Default::default() });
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
        mood: FIGHT,
        sounds,
        music_volume: 1.0,
        sfx_volume: 1.0,
        ..Default::default()
    };
    let Some(start) = cpu_seconds() else { return };
    render(bank.clone(), &take);
    let load = (cpu_seconds().unwrap_or(start) - start) / take.seconds as f64;
    println!("busy boss fight: {:.1} % of one core; bank: {:.1} MB", load * 100.0, bank.bytes() as f32 / 1e6);
    assert!(load < 0.5, "{load}");
}
