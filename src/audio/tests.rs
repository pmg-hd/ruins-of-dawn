use super::{bank::Bank, *};
use std::sync::OnceLock;

fn bank() -> Arc<Bank> {
    static BANK: OnceLock<Arc<Bank>> = OnceLock::new();
    BANK.get_or_init(Bank::complete).clone()
}

/// Writes every track and effect as WAV into `AUDIO_OUT`, to be inspected with external tools.
#[test]
#[ignore = "tool: AUDIO_OUT=dir cargo test --release --lib audio::tests::export -- --ignored"]
fn export() {
    let Some(dir) = std::env::var_os("AUDIO_OUT").map(std::path::PathBuf::from) else { return };
    for m in &themes::MUSIC[1..] {
        let song = themes::compose(*m);
        let seconds = song.beats * song.beat_secs() + 6.0;
        let take = Take { seconds, music: *m, music_volume: 1.0, sfx_volume: 0.0, ..Default::default() };
        write_wav(&dir.join(format!("music_{m:?}.wav")), &render_with(bank(), &take));
    }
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

#[test]
fn a_busy_moment_stays_clean() {
    let sounds = (0..60).map(|i| (0.5 + i as f32 * 0.05, sfx::ALL[i % sfx::ALL.len()], vec3((i % 7) as f32 - 3.0, 0.0, 3.0))).collect();
    let take = Take { seconds: 5.0, music: Music::Boss, sounds, cues: vec![(3.0, Music::Explore)], music_volume: 1.0, sfx_volume: 1.0 };
    let x = render_with(bank(), &take);
    assert!(x.iter().all(|v| v.is_finite() && v.abs() < 1.0));
}
