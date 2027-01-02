//! Records the score: plays every distinct cell once, levels the layers and writes the assets of the player.
//!
//! `MUSIC_THEME=canopy cargo test --release bake_score -- --ignored --nocapture` rewrites the files of that level in `assets/music`; without
//! `MUSIC_THEME` it does all of them. Set `MUSIC_CACHE` to a folder to keep recordings between runs, `MUSIC_FORGET` to the instruments
//! (`Piano,Harp`) that sound different now, and `MUSIC_OUT` to write somewhere else.
use super::{
    Part,
    band::{self, Inst, Luck},
    cues::Draft,
    score::{Layer, Note, Piece},
    stage::Stage,
};
use crate::music::{
    Mood,
    bank::{self, Bank, Index, Rate, TICKS},
    codec::{
        Reader,
        encode::{Care, encode},
    },
};
use crate::types::Music;
use std::{
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering::Relaxed},
    },
};
use tono_core::dsp::loudness_lufs_gated;

/// Every quantised recording starts this many ticks before its first beat, so that slow attacks and early players have room.
const LEAD: u32 = TICKS / 25;

/// Loudness of a layer written at 0 dB.
const REFERENCE: f32 = -20.0;

/// Count up after changing the way of recording, or old recordings in the cache live on.
const SOUND: u64 = 1;

/// Notes that are recorded together; equal takes share one recording.
#[derive(Clone, Debug)]
pub struct Take {
    pub notes: Vec<Note>,
    pub beat: f32,
    pub secs: f32,
    pub rate: Rate,
    pub lead: u32,
}
impl Take {
    fn seed(&self) -> u64 {
        let mut h = DefaultHasher::new();
        (self.beat.to_bits(), self.secs.to_bits(), self.rate, self.lead).hash(&mut h);
        for n in &self.notes {
            let fine = |x: f32| (x * 1_000.0).round() as i64;
            (fine(n.at), fine(n.len), n.key, fine(n.vel), n.inst).hash(&mut h);
        }
        h.finish()
    }

    /// All notes together at the full rate, with their natural tails.
    fn record(&self, trims: &HashMap<Inst, f32>) -> Vec<f32> {
        let seed = self.seed();
        let mut out = vec![0.0f32; ((self.secs + 9.0) * band::RATE as f32) as usize];
        for (i, n) in self.notes.iter().enumerate() {
            let mut luck = Luck(seed ^ (i as u64) << 40);
            // Nobody plays exactly on the grid. Slow attacks start early, so that they are heard on it.
            let late = (n.inst.looseness() * luck.either() - n.inst.attack()).max(-(self.lead as f32) / TICKS as f32);
            let vel = (n.vel * (1.0 + 0.07 * luck.either())).clamp(0.05, 1.0);
            let start = ((self.lead as f32 / TICKS as f32 + n.at * self.beat + late) * band::RATE as f32).max(0.0) as usize;
            let level = trims[&n.inst] * n.vel.powf(1.5) * (1.0 + 0.06 * luck.either());
            let held = (n.len * self.beat * n.inst.length()).max(0.05);
            for (o, x) in out[start..].iter_mut().zip(band::play(n.inst, n.key, held, vel, luck.next() >> 20)) {
                *o += x * level;
            }
        }
        // No rumble below the drums, and some air for the whole orchestra.
        let pole = |hz: f32| 1.0 - (-std::f32::consts::TAU * hz / band::RATE as f32).exp();
        let (rumble, body, mut a, mut b) = (pole(48.0), pole(2_000.0), 0.0f32, 0.0f32);
        for v in &mut out {
            a += rumble * (*v - a);
            *v -= a;
            b += body * (*v - b);
            *v += 0.9 * (*v - b);
        }
        out
    }
}

/// Low-pass and keep one sample out of `48 kHz / rate`.
fn resample(x: &[f32], rate: Rate) -> Vec<f32> {
    let factor = (band::RATE / rate.hz()) as usize;
    if factor == 1 {
        return x.to_vec();
    }
    let half = 48 * factor as isize;
    let cutoff = 0.455 / factor as f64;
    let kernel: Vec<f32> = (-half..=half)
        .map(|i| {
            let (t, w) = (i as f64 * std::f64::consts::PI, (i as f64 / half as f64 * std::f64::consts::FRAC_PI_2).cos());
            let sinc = if i == 0 { 2.0 * cutoff } else { (2.0 * cutoff * t).sin() / t };
            (sinc * w * w) as f32
        })
        .collect();
    (0..x.len() / factor)
        .map(|i| {
            let from = (i * factor) as isize - half;
            let skip = (-from).max(0) as usize;
            kernel[skip..].iter().zip(&x[(from.max(0)) as usize..]).map(|(k, x)| k * x).sum()
        })
        .collect()
}

/// Cuts the tail where it can no longer be heard and fades the last 60 ms.
fn trim(x: &mut Vec<f32>, rate: Rate) {
    let window = rate.hz() as usize / 50;
    let power: Vec<f32> = x.chunks(window).map(|w| w.iter().map(|v| v * v).sum::<f32>() / window as f32).collect();
    let loudest = power.iter().copied().fold(0.0, f32::max);
    let last = power.iter().rposition(|&p| p > loudest * 10f32.powf(-4.3)).unwrap_or(0);
    x.truncate((last + 3) * window);
    let (n, fade) = (x.len(), window * 3);
    for (i, v) in x[n - fade.min(n)..].iter_mut().enumerate() {
        *v *= 1.0 - i as f32 / fade as f32;
    }
}

/// Distinct takes, and where each layer uses them.
#[derive(Default)]
pub struct Session {
    pub takes: Vec<Take>,
    known: HashMap<u64, usize>,
}
impl Session {
    /// Cells of a layer: the take, and the gain of the hairpin at that place.
    pub fn split(&mut self, layer: &Layer, beat: f32, meter: u32, bars: u32, lead: u32) -> Vec<Option<(u32, f32)>> {
        let bars = if layer.cycle > 0 { layer.cycle } else { bars };
        let span = (layer.cell * meter) as f32;
        assert_eq!(bars % layer.cell, 0, "{}: {bars} bars do not split into cells of {}", layer.name, layer.cell);
        let cells = (0..bars / layer.cell).map(|c| {
            let from = c as f32 * span;
            let inside = |n: &&Note| n.at >= from - 0.001 && n.at < from + span - 0.001;
            let notes: Vec<Note> = layer.notes.iter().filter(inside).map(|n| Note { at: n.at - from, ..*n }).collect();
            if notes.is_empty() {
                return None;
            }
            let take = Take { notes, beat, secs: span * beat, rate: layer.rate, lead };
            let id = *self.known.entry(take.seed()).or_insert_with(|| {
                self.takes.push(take);
                self.takes.len() - 1
            });
            let middle = from + span / 2.0;
            let pin = layer.hairpins.iter().find(|h| middle >= h.0 && middle < h.1);
            Some((id as u32, pin.map_or(1.0, |h| h.2 + (h.3 - h.2) * (middle - h.0) / (h.1 - h.0))))
        });
        cells.collect()
    }
}

/// The index before anything is recorded: every cell stands for its take.
pub fn draft(session: &mut Session, pieces: &[Piece], cues: &[Draft]) -> Index {
    let layer = |l: &Layer, cells| bank::Layer {
        name: l.name.into(),
        pan: l.pan,
        hall: l.hall,
        wide: l.wide,
        fades: l.fades.clone(),
        pass: l.pass,
        cycle: l.cycle,
        rest: l.rest,
        step: l.cell,
        cells,
    };
    let pieces_in = pieces.iter().map(|p| bank::Piece {
        music: p.music,
        home: p.home,
        bpm: p.bpm,
        meter: p.meter,
        entries: p.entries.clone(),
        returns: p.returns.clone(),
        loops: p.loops.clone(),
        layers: p.layers.iter().map(|l| layer(l, session.split(l, p.beat_secs(), p.meter, p.bars, LEAD))).collect(),
        lufs: 0.0,
    });
    let pieces_in = pieces_in.collect();
    let cues_in = cues.iter().map(|c| {
        let p = &c.score;
        let ticks = |secs: f32| (secs * TICKS as f32) as u32;
        let lead = if c.at_once() { 0 } else { LEAD };
        bank::Cue {
            moment: c.moment,
            home: c.home,
            grid: c.grid,
            duck: 10f32.powf(c.duck / 20.0),
            len: ticks(p.beats_total() * p.beat_secs()),
            alone: ticks(c.alone),
            layers: p.layers.iter().map(|l| layer(l, session.split(l, p.beat_secs(), p.meter, p.bars, lead))).collect(),
        }
    });
    let cues_in = cues_in.collect();
    Index { pieces: pieces_in, cues: cues_in, cells: vec![], stamp: stamp(session, pieces, cues) }
}

/// Fingerprint of everything that the recordings depend on, apart from the sound of the instruments.
fn stamp(session: &Session, pieces: &[Piece], cues: &[Draft]) -> u64 {
    let mut h = DefaultHasher::new();
    session.takes.iter().for_each(|t| t.seed().hash(&mut h));
    for p in pieces.iter().chain(cues.iter().map(|c| &c.score)) {
        // Rounded, so that no computer finds another last digit.
        let fine = |x: f32| (x * 1_000.0).round() as i64;
        (p.music as u8, p.home, fine(p.bpm), p.meter, fine(p.db), &p.entries, &p.returns, &p.loops).hash(&mut h);
        for l in &p.layers {
            (l.name, [l.db, l.pan, l.hall, l.wide].map(fine), l.rate, l.cell, l.pass, l.cycle, l.rest).hash(&mut h);
            l.fades.iter().for_each(|f| (f.0 as u8, fine(f.1), fine(f.2)).hash(&mut h));
            l.hairpins.iter().for_each(|p| [p.0, p.1, p.2, p.3].map(fine).hash(&mut h));
        }
    }
    h.finish()
}

/// Runs `job` for every number below `n` on two threads.
fn in_parallel<T: Send>(n: usize, job: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let done = Mutex::new(Vec::with_capacity(n));
    std::thread::scope(|s| {
        for _ in 0..2 {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Relaxed);
                    if i >= n {
                        return;
                    }
                    let made = job(i);
                    done.lock().unwrap().push((i, made));
                }
            });
        }
    });
    let mut done = done.into_inner().unwrap();
    done.sort_by_key(|d| d.0);
    done.into_iter().map(|d| d.1).collect()
}

/// Gains that make the instruments of these takes equally loud.
fn trims(takes: &[Take], cache: &Cache) -> HashMap<Inst, f32> {
    let used: Vec<Inst> = Inst::ALL.into_iter().filter(|i| takes.iter().any(|t| t.notes.iter().any(|n| n.inst == *i))).collect();
    let one = |i: usize| {
        let inst = used[i];
        let measure = || {
            let keys = inst.reference();
            let loud = keys.iter().map(|&key| {
                let mut x = band::play(inst, key, 0.8, 0.7, 5);
                x.resize(x.len().max(band::RATE as usize), 0.0);
                loudness_lufs_gated(&[&x], band::RATE)
            });
            vec![10f32.powf((REFERENCE - loud.sum::<f32>() / keys.len() as f32) / 20.0)]
        };
        (inst, cache.get(&format!("{inst:?}"), cache.forgets(inst), measure)[0])
    };
    in_parallel(used.len(), one).into_iter().collect()
}

/// Keeps what takes long to compute between two bakes.
struct Cache {
    dir: Option<String>,
    forget: Vec<String>,
}
impl Cache {
    fn open() -> Self {
        let forget = std::env::var("MUSIC_FORGET").unwrap_or_default().split(',').map(String::from).collect();
        Self { dir: std::env::var("MUSIC_CACHE").ok(), forget }
    }
    fn forgets(&self, inst: Inst) -> bool {
        self.forget.contains(&format!("{inst:?}"))
    }
    fn get(&self, name: &str, stale: bool, make: impl Fn() -> Vec<f32>) -> Vec<f32> {
        let file = self.dir.as_ref().map(|dir| format!("{dir}/{name}.f32"));
        if let Some(bytes) = file.as_ref().filter(|_| !stale).and_then(|f| std::fs::read(f).ok()) {
            return bytes.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
        }
        let x = make();
        if let Some(file) = file {
            // Several bakes may share the folder: nobody must find half a file.
            let draft = format!("{file}.{}", std::process::id());
            std::fs::write(&draft, x.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
            std::fs::rename(draft, file).unwrap();
        }
        x
    }
}

/// Loudness of a layer played once through, at its own rate.
fn loudness(layer: &bank::Layer, step: usize, recordings: &[Vec<f32>], hz: u32) -> f32 {
    let mut all = vec![0.0f32; step * layer.cells.len() + hz as usize * 10];
    for (i, (cell, gain)) in layer.cells.iter().enumerate().filter_map(|(i, c)| c.map(|c| (i, c))) {
        for (o, x) in all[i * step..].iter_mut().zip(&recordings[cell as usize]) {
            *o += x * gain;
        }
    }
    loudness_lufs_gated(&[&all], hz)
}

/// Loudness of one round of a piece, as she hears it at a walk or in the middle of a fight.
fn round(bank: &Arc<Bank>, part: Part, music: Music) -> f32 {
    let theme = part.unwrap_or_default();
    let mut stage = Stage::with(bank.clone(), vec![(theme, bank.clone())]);
    let fight = matches!(music, Music::Combat | Music::Boss);
    let mood = Mood { theme, scene: music, motion: if fight { 0.8 } else { 0.5 }, danger: if fight { 0.6 } else { 0.0 }, ..Mood::default() };
    let piece = bank.index.pieces.iter().find(|p| p.music == music).expect("a piece of this bank");
    let secs = piece.bar() as f32 / TICKS as f32 * piece.loops.iter().map(|l| l.1).max().unwrap_or(0) as f32;
    let x = stage.run(secs.min(240.0), mood);
    let [l, r] = [0, 1].map(|c| x.iter().skip(c).step_by(2).copied().collect::<Vec<f32>>());
    loudness_lufs_gated(&[&l, &r], band::RATE)
}

/// Index and blob of a part of the score.
pub fn bake(part: Part) -> Bank {
    let (pieces, _) = super::written(part);
    let cues = super::cues(part, &pieces);
    let mut session = Session::default();
    let mut index = draft(&mut session, &pieces, &cues);
    let cache = Cache::open();
    let trims = trims(&session.takes, &cache);
    let recordings = in_parallel(session.takes.len(), |i| {
        let take = &session.takes[i];
        cache.get(&format!("{:016x}", take.seed() ^ SOUND), take.notes.iter().any(|n| cache.forgets(n.inst)), || {
            let mut x = resample(&take.record(&trims), take.rate);
            trim(&mut x, take.rate);
            x
        })
    });

    // Level the layers.
    let level = |layers: &mut [bank::Layer], written: &[Layer], bar: f32, trim: f32| {
        for (l, w) in layers.iter_mut().zip(written) {
            let step = (l.step as f32 * bar * w.rate.hz() as f32) as usize;
            let gain = 10f32.powf((REFERENCE + w.db + trim - loudness(l, step, &recordings, w.rate.hz())) / 20.0);
            l.cells.iter_mut().flatten().for_each(|c| c.1 *= gain);
        }
    };
    for (p, w) in index.pieces.iter_mut().zip(&pieces) {
        level(&mut p.layers, &w.layers, w.beat_secs() * w.meter as f32, w.db);
    }
    for (c, w) in index.cues.iter_mut().zip(&cues) {
        level(&mut c.layers, &w.score.layers, w.score.beat_secs() * w.score.meter as f32, w.score.db);
    }

    // Compress. What only accompanies is covered by the melody and needs less precision.
    let mut presence = vec![(-8.0f32, 1e-6f32); recordings.len()];
    let written = pieces.iter().flat_map(|p| &p.layers).chain(cues.iter().flat_map(|c| &c.score.layers));
    for (l, w) in index.pieces.iter().flat_map(|p| &p.layers).chain(index.cues.iter().flat_map(|c| &c.layers)).zip(written) {
        for (cell, gain) in l.cells.iter().flatten() {
            let p = &mut presence[*cell as usize];
            *p = (p.0.max(w.db.min(0.0)), p.1.max(*gain));
        }
    }
    let coded = in_parallel(recordings.len(), |i| {
        let (x, take) = (&recordings[i], &session.takes[i]);
        let peak = x.iter().fold(1e-6f32, |m, v| m.max(v.abs()));
        let x: Vec<f32> = x.iter().map(|v| v * 0.8 / peak).collect();
        let (db, gain) = presence[i];
        let below = take.notes.iter().map(|n| n.inst.purity()).fold(0.0, f32::max) + 0.35 * db;
        let bytes = encode(&x, Care { below, quiet: 10f32.powf(-80.0 / 20.0) / (gain * peak / 0.8), hz: take.rate.hz() as f32 });
        (bytes, peak / 0.8, x)
    });
    let mut blob = vec![];
    let mut report: HashMap<(Rate, String), (f64, f64, f64, f64)> = HashMap::new();
    for ((bytes, gain, x), take) in coded.iter().zip(&session.takes) {
        let cell = bank::Cell { at: blob.len() as u32, len: x.len() as u32, rate: take.rate, gain: *gain };
        blob.extend_from_slice(bytes);
        let mut back = vec![0.0; x.len()];
        Reader::new(&bank::Cell { at: 0, ..cell }).read(bytes, &mut back);
        let power = |x: &mut dyn Iterator<Item = f32>| x.map(|v| (v * v) as f64).sum::<f64>();
        let (signal, noise) = (power(&mut x.iter().copied()), power(&mut x.iter().zip(&back).map(|(a, b)| a - b)));
        if let Ok(dir) = std::env::var("MUSIC_DUMP") {
            let both = x.iter().chain(&back).flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>();
            std::fs::write(format!("{dir}/{}_{:?}_{:?}.f32", index.cells.len(), take.rate, take.notes[0].inst), both).unwrap();
        }
        let mut names: Vec<String> = take.notes.iter().map(|n| format!("{:?}", n.inst)).collect();
        names.sort();
        names.dedup();
        let r = report.entry((take.rate, names.join("+"))).or_default();
        *r = (r.0 + x.len() as f64 / take.rate.hz() as f64, r.1 + bytes.len() as f64, r.2 + signal, r.3 + noise);
        index.cells.push(cell);
    }
    let mut rows: Vec<_> = report.into_iter().collect();
    rows.sort_by(|a, b| b.1.1.total_cmp(&a.1.1));
    println!("{:<52} {:>8} {:>8} {:>6} {:>6}", "instruments", "seconds", "KB", "bits", "SNR");
    for ((rate, name), (secs, bytes, signal, noise)) in rows {
        let snr = 10.0 * (signal / noise).log10();
        println!("{:<52} {secs:>8.1} {:>8.0} {:>6.2} {snr:>6.1}", format!("{rate:?} {name}"), bytes / 1e3, bytes * 8.0 / secs / rate.hz() as f64);
    }
    let mut seen = vec![false; index.cells.len()];
    println!();
    let mut size = |layers: &[bank::Layer]| {
        let used = layers.iter().flat_map(|l| &l.cells).flatten().map(|c| c.0 as usize).filter(|&c| !std::mem::replace(&mut seen[c], true));
        used.map(|c| index.cells.get(c + 1).map_or(blob.len(), |n| n.at as usize) - index.cells[c].at as usize).sum::<usize>() / 1000
    };
    for p in &index.pieces {
        let layers: Vec<String> = p.layers.iter().map(|l| format!("{} {}", l.name, size(std::slice::from_ref(l)))).collect();
        println!("{:?}: {}", p.music, layers.join(", "));
    }
    println!("cues {}", index.cues.iter().map(|c| size(&c.layers)).sum::<usize>());
    println!("{}: {} cells, {:.2} MB", super::name(part), session.takes.len(), blob.len() as f32 / 1e6);

    let bank = Arc::new(Bank { index, blob });
    let loud = in_parallel(bank.index.pieces.len(), |i| round(&bank, part, bank.index.pieces[i].music));
    let Ok(mut bank) = Arc::try_unwrap(bank) else { unreachable!("the stages are gone") };
    for ((p, lufs), w) in bank.index.pieces.iter_mut().zip(loud).zip(&pieces) {
        p.lufs = lufs;
        let advice = match target(p.music) {
            Some((aim, _)) if part.is_some() => format!("; for {aim:.1} LUFS set its `db` to {:.1}", w.db + aim - lufs),
            _ => String::new(),
        };
        println!("{:?}: {lufs:.1} LUFS{advice}", p.music);
    }
    bank
}

/// Loudness that the music of every level has, and how far it may be off: that of Marenza.
pub fn target(music: Music) -> Option<(f32, f32)> {
    match music {
        Music::Explore | Music::Temple => Some((-18.9, 0.75)),
        Music::Combat => Some((-15.4, 1.0)),
        _ => None,
    }
}

#[test]
#[ignore = "rewrites assets/music, takes minutes"]
fn bake_score() {
    let dir = std::env::var("MUSIC_OUT").ok().filter(|d| !d.is_empty()).unwrap_or_else(|| concat!(env!("CARGO_MANIFEST_DIR"), "/assets/music").into());
    std::fs::create_dir_all(&dir).unwrap();
    for part in super::parts_asked_for() {
        if !super::written(part).1 && std::env::var("MUSIC_THEME").is_err() {
            println!("{}: nobody has written it yet", super::name(part));
            continue;
        }
        let bank = bake(part);
        let (index, blob) = part.map_or(("score.json".into(), "cells.bin".into()), |t| (format!("{}.json", t.name()), format!("{}.bin", t.name())));
        std::fs::write(Path::new(&dir).join(index), serde_json::to_vec(&bank.index).unwrap()).unwrap();
        std::fs::write(Path::new(&dir).join(blob), bank.blob).unwrap();
    }
}

#[test]
#[ignore = "prints how much there is to record"]
fn count_score() {
    for part in super::parts_asked_for() {
        let (pieces, _) = super::written(part);
        let mut session = Session::default();
        draft(&mut session, &pieces, &super::cues(part, &pieces));
        let mut secs: HashMap<(Rate, Vec<String>), (usize, f32, f32)> = HashMap::new();
        for t in &session.takes {
            let mut names: Vec<String> = t.notes.iter().map(|n| format!("{:?}", n.inst)).collect();
            names.sort();
            names.dedup();
            let work: f32 = t.notes.iter().map(|n| n.len * t.beat + 1.0).sum();
            let e = secs.entry((t.rate, names)).or_default();
            *e = (e.0 + 1, e.1 + t.secs, e.2 + work);
        }
        let mut rows: Vec<_> = secs.into_iter().collect();
        rows.sort_by(|a, b| b.1.1.total_cmp(&a.1.1));
        let mut total = (0.0, 0.0);
        for ((rate, names), (n, s, w)) in &rows {
            println!("{rate:?} {n:>4} cells {s:>7.1} s, {w:>7.0} note-seconds {}", names.join("+"));
            total = (total.0 + s * rate.hz() as f32 / 24_000.0, total.1 + w);
        }
        println!("{}: {:.0} s at the middle rate, {:.0} note-seconds", super::name(part), total.0, total.1);
    }
}
