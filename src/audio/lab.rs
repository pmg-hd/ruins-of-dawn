//! Mixing desk for whoever tunes the sound: ignored tests that export audio, scores and level tables.
use super::{bank::Bank, tests::bank, *};

/// Writes every track and effect as WAV into `AUDIO_OUT`, to be inspected with external tools.
#[test]
#[ignore = "tool: AUDIO_OUT=dir cargo test --release --lib audio::lab::export -- --ignored"]
fn export() {
    let Some(dir) = std::env::var_os("AUDIO_OUT").map(std::path::PathBuf::from) else { return };
    for m in &themes::MUSIC[1..] {
        let song = themes::compose(*m);
        let seconds = song.beats * song.beat_secs() + 6.0;
        let take = Take { seconds, music: *m, music_volume: 1.0, sfx_volume: 0.0, ..Default::default() };
        write_wav(&dir.join(format!("music_{m:?}.wav")), &render_with(bank(), &take));
    }
}

/// Writes a minute of imaginary play into `AUDIO_OUT`: every transition, plus a dense layer of effects.
#[test]
#[ignore = "tool: AUDIO_OUT=dir cargo test --lib audio::lab::export_scene -- --ignored"]
fn export_scene() {
    let Some(dir) = std::env::var_os("AUDIO_OUT").map(std::path::PathBuf::from) else { return };
    let mut sounds = vec![];
    let mut walk = |from: f32, to: f32, s: Sfx| {
        let steps = ((to - from) / 0.34) as usize;
        sounds.extend((0..steps).map(|i| (from + i as f32 * 0.34, s, vec3(0.2, -1.5, 4.0))));
    };
    walk(4.0, 14.0, Sfx::StepGrass);
    walk(40.0, 50.0, Sfx::StepStone);
    let shots = (0..24).map(|i| {
        (17.0 + i as f32 * 0.27, if i % 3 == 2 { Sfx::ShotHit } else { Sfx::Shot }, vec3(0.5, 0.0, 4.0 + (i % 3) as f32 * 5.0))
    });
    sounds.extend(shots);
    use Sfx::*;
    let story = [
        (6.0, Jump),
        (6.6, Land),
        (8.0, Gem),
        (8.6, Gem),
        (9.2, Gem),
        (11.0, Grapple),
        (12.4, GrappleRelease),
        (13.0, HardLand),
        (15.5, EnemyAlert),
        (18.2, EnemyShot),
        (19.4, Dodge),
        (20.5, MeleeSwing),
        (20.7, MeleeHit),
        (21.5, Hurt),
        (24.0, EnemyDie),
        (30.0, Heal),
        (33.0, Checkpoint),
        (42.0, Lever),
        (44.0, BlockPush),
        (44.8, BlockPush),
        (46.0, PlateDown),
        (47.0, DoorOpen),
        (52.0, BossRoar),
        (56.0, BossSlam),
        (59.0, BossSlam),
        (62.0, EnemyHit),
        (64.0, EnemyDie),
        (67.0, Relic),
    ];
    sounds.extend(story.map(|(t, s)| (t, s, vec3(0.0, 0.0, 6.0))));
    sounds.sort_by(|a, b| a.0.total_cmp(&b.0));
    let changes =
        vec![(15.6, Music::Combat), (25.0, Music::Explore), (38.0, Music::Temple), (51.5, Music::Boss), (66.5, Music::Victory)];
    let take =
        Take { seconds: 85.0, music: Music::Explore, sounds, changes, music_volume: 0.8, sfx_volume: 0.9, ..Default::default() };
    write_wav(&dir.join("scene.wav"), &render_with(bank(), &take));
}

/// Writes a middle zone of every timbre and every variant of every effect as WAV into `AUDIO_OUT`.
#[test]
#[ignore = "tool: AUDIO_OUT=dir cargo test --lib audio::lab::export_samples -- --ignored"]
fn export_samples() {
    let Some(dir) = std::env::var_os("AUDIO_OUT").map(std::path::PathBuf::from) else { return };
    let bank = bank();
    let write = |name: String, sample: &sample::Sample| {
        let mut x = vec![];
        let mut pos = sample::Playhead::START;
        loop {
            let mut block = dsp::SILENCE;
            let more = sample.read(&mut pos, 1.0, &mut block);
            x.extend(block.as_flattened());
            if !more || x.len() > 3 * 2 * SAMPLE_RATE as usize {
                break;
            }
        }
        write_wav(&dir.join(name), &x);
    };
    for t in instruments::TIMBRES {
        let zones = bank.timbre(t).unwrap_or_default();
        write(format!("inst_{t:?}.wav"), &zones[zones.len() / 2]);
    }
    for cue in sfx::Cue::all() {
        for (i, s) in bank.cue(cue).unwrap_or_default().iter().enumerate() {
            write(format!("sfx_{cue:?}_{i}.wav").replace(['(', ')'], ""), s);
        }
    }
}

/// Prints the score as CSV: track, bpm, kind, start, length, key or symbol, velocity, instrument.
#[test]
#[ignore = "tool: cargo test --lib audio::lab::print_score -- --ignored --nocapture"]
fn print_score() {
    for &m in &themes::MUSIC[1..] {
        let song = themes::compose(m);
        let beat = song.beat_secs();
        for s in &song.sections {
            println!("CSV,{m:?},{beat},section,{s},0,0,0,");
        }
        for c in &song.chords {
            println!("CSV,{m:?},{beat},chord,{},{},{},0,{:?}", c.at, c.len, c.bass, c.tones);
        }
        for (kind, notes) in [("note", &song.notes), ("lead", &song.melody)] {
            for n in notes {
                println!("CSV,{m:?},{beat},{kind},{},{},{},{},{:?}", n.at, n.len, n.key, n.vel, n.inst);
            }
        }
    }
}

/// Level of every instrument in every section, in dB: the view of a mixing desk.
#[test]
#[ignore = "tool: AUDIO_TRACK=Title cargo test --lib audio::lab::stems -- --ignored --nocapture"]
fn stems() {
    let only = std::env::var("AUDIO_TRACK").unwrap_or_default();
    for &m in themes::MUSIC[1..].iter().filter(|m| only.is_empty() || only == format!("{m:?}")) {
        let full = themes::compose(m);
        let part = |name: String, keep: &dyn Fn(&score::Note) -> bool| {
            let mut song = full.clone();
            song.notes.retain(keep);
            println!("{name:>11} {}", section_levels(m, song).iter().map(|l| format!("{l:7.1}")).collect::<String>());
        };
        let is_melody = |n: &score::Note| full.melody.iter().any(|l| l.at == n.at && l.key == n.key && l.inst == n.inst);
        println!("\n{m:?}");
        let mut instruments = full.instruments.clone();
        instruments.sort_by_key(|i| *i as usize);
        for inst in instruments {
            part(format!("{inst:?}"), &|n| n.inst == inst);
        }
        part("= melody".into(), &is_melody);
        part("= rest".into(), &|n| !is_melody(n));
        part("= all".into(), &|_| true);
    }
}

fn section_levels(m: Music, song: score::Song) -> Vec<f32> {
    let (beat, end) = (song.beat_secs(), song.beats);
    let sections = song.sections.clone();
    let take = Take { seconds: end * beat, music: m, music_volume: 1.0, ..Default::default() };
    let x = render_with(Bank::with_song(m, song), &take);
    let mono: Vec<f32> = x.as_chunks::<2>().0.iter().map(|[l, r]| (l + r) * 0.5).collect();
    let at = |beats: f32| ((beats * beat * dsp::RATE) as usize).min(mono.len());
    (0..sections.len())
        .map(|i| {
            let part = &mono[at(sections[i])..at(sections.get(i + 1).copied().unwrap_or(end))];
            20.0 * sample::weighted_rms(part).max(1e-6).log10()
        })
        .collect()
}

fn write_wav(path: &std::path::Path, x: &[f32]) {
    let mut b = Vec::with_capacity(44 + x.len() * 2);
    let bytes = x.len() as u32 * 2;
    b.extend(b"RIFF");
    b.extend((36 + bytes).to_le_bytes());
    b.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
    b.extend(SAMPLE_RATE.to_le_bytes());
    b.extend((SAMPLE_RATE * 4).to_le_bytes());
    b.extend(b"\x04\0\x10\0data");
    b.extend(bytes.to_le_bytes());
    b.extend(x.iter().flat_map(|v| ((v * 32_767.0) as i16).to_le_bytes()));
    std::fs::write(path, b).expect("write wav");
}

/// Writes half a minute of the ambient bed alone in several places.
#[test]
#[ignore = "tool: AUDIO_OUT=dir cargo test --lib audio::lab::export_ambience -- --ignored"]
fn export_ambience() {
    let Some(dir) = std::env::var_os("AUDIO_OUT").map(std::path::PathBuf::from) else { return };
    let near = Some(vec3(2.0, 0.0, -5.0));
    let places = [
        ("outdoors", Surroundings::default()),
        ("inside", Surroundings { indoors: true, ..Default::default() }),
        ("waterfall", Surroundings { water: near, ..Default::default() }),
        ("brazier", Surroundings { indoors: true, fire: near, ..Default::default() }),
    ];
    for (name, around) in places {
        let take = Take { seconds: 30.0, sfx_volume: 0.9, around, ..Default::default() };
        write_wav(&dir.join(format!("ambience_{name}.wav")), &render_with(bank(), &take));
    }
}

/// Plays five seconds through a real SDL stream. With SDL's disk driver the output can be inspected:
/// `SDL_AUDIO_DRIVER=disk SDL_AUDIO_DISK_OUTPUT_FILE=out.raw cargo test --lib audio::lab::through_sdl -- --ignored`
#[test]
#[ignore = "tool: needs an audio driver, see its documentation"]
fn through_sdl() {
    let sdl = sdl3::init().expect("SDL");
    let mut audio = Audio::new(Some(&sdl));
    assert!(audio.out.is_some(), "no audio device");
    audio.volumes(0.8, 0.9);
    audio.score(Mood { scene: Music::Title, ..Default::default() }, &[]);
    let pause = |ms| std::thread::sleep(std::time::Duration::from_millis(ms));
    pause(1500);
    for i in 0..60 {
        audio.set_listener(vec3(i as f32 * 0.05, 0.0, 0.0), Vec3::X);
        audio.play(sfx::ALL[i % sfx::ALL.len()], Vec3::Z * 4.0);
        pause(40);
    }
    audio.suspend(true);
    pause(200);
    audio.suspend(false);
    pause(900);
}

/// Writes the impulse responses of the concert hall and the two game spaces into `AUDIO_OUT`.
#[test]
#[ignore = "tool: AUDIO_OUT=dir cargo test --lib audio::lab::export_reverbs -- --ignored"]
fn export_reverbs() {
    let Some(dir) = std::env::var_os("AUDIO_OUT").map(std::path::PathBuf::from) else { return };
    for (name, room) in [("hall", engine::HALL), ("outdoors", engine::OUTDOORS), ("temple", engine::TEMPLE)] {
        let mut reverb = dsp::Reverb::new(room);
        let mut x = vec![];
        for i in 0..SAMPLE_RATE as usize * 4 / dsp::BLOCK {
            let mut input = dsp::SILENCE;
            input[0] = [(i == 0) as u8 as f32; 2];
            let mut out = dsp::SILENCE;
            reverb.run(&input, &mut out, 1.0);
            x.extend_from_slice(out.as_flattened());
        }
        write_wav(&dir.join(format!("reverb_{name}.wav")), &x);
    }
}

/// Prints how long each piece of the bank takes to synthesise, in the order in which it happens.
#[test]
#[ignore = "tool: cargo test --release --lib audio::lab::synthesis_times -- --ignored --nocapture"]
fn synthesis_times() {
    let start = std::time::Instant::now();
    let clock = |what: &dyn std::fmt::Debug| println!("{:6.0} ms  {what:?}", start.elapsed().as_secs_f32() * 1000.0);
    themes::MUSIC.into_iter().for_each(|m| drop(themes::compose(m)));
    clock(&"songs");
    for t in instruments::TIMBRES {
        t.synthesise();
        clock(&t);
    }
    sfx::Cue::all().for_each(|c| drop(c.synthesise()));
    clock(&"effects");
}
