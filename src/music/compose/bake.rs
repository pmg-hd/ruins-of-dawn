//! Records the score: plays every distinct cell once, levels the layers and writes the assets of the player.
//!
//! `cargo test --release bake_score -- --ignored` rewrites `assets/music`. Set `MUSIC_CACHE` to a folder to keep recordings between runs, and
//! `MUSIC_FORGET` to the instruments (`Piano,Harp`) that sound different now.
use super::{
    band::{self, Inst, Luck},
    cues, pieces,
    score::{Layer, Note},
};
use crate::music::{
    bank::{self, Index, Rate, TICKS},
    codec::{
        Reader,
        encode::{Care, encode},
    },
};
use std::{
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
    path::Path,
    sync::{
        Mutex,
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

pub fn draft(session: &mut Session) -> Index {
    let layer = |l: &Layer, cells| bank::Layer {
        name: l.name.into(),
        pan: l.pan,
        hall: l.hall,
        wide: l.wide,
        fades: l.fades.clone(),
        pass: l.pass,
        cycle: l.cycle,
        step: l.cell,
        cells,
    };
    let pieces = pieces::all().into_iter().map(|p| bank::Piece {
        music: p.music,
        bpm: p.bpm,
        meter: p.meter,
        entries: p.entries.clone(),
        loops: p.loops.clone(),
        layers: p.layers.iter().map(|l| layer(l, session.split(l, p.beat_secs(), p.meter, p.bars, LEAD))).collect(),
    });
    let pieces = pieces.collect();
    let cues = cues::all().into_iter().map(|c| {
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
    let cues = cues.collect();
    Index { pieces, cues, cells: vec![] }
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

/// Gains that make all instruments equally loud.
fn trims() -> HashMap<Inst, f32> {
    let one = |i: usize| {
        let inst = Inst::ALL[i];
        let keys = inst.reference();
        let loud = keys.iter().map(|&key| {
            let mut x = band::play(inst, key, 0.8, 0.7, 5);
            x.resize(x.len().max(band::RATE as usize), 0.0);
            loudness_lufs_gated(&[&x], band::RATE)
        });
        (inst, 10f32.powf((REFERENCE - loud.sum::<f32>() / keys.len() as f32) / 20.0))
    };
    in_parallel(Inst::ALL.len(), one).into_iter().collect()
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

/// Index and blob of the whole score.
pub fn bake() -> (Index, Vec<u8>) {
    let mut session = Session::default();
    let mut index = draft(&mut session);
    let trims = trims();
    let cache = std::env::var("MUSIC_CACHE").ok();
    let forget = std::env::var("MUSIC_FORGET").unwrap_or_default();
    let recordings = in_parallel(session.takes.len(), |i| {
        let take = &session.takes[i];
        let file = cache.as_ref().map(|dir| format!("{dir}/{:016x}.f32", take.seed() ^ SOUND));
        let stale = take.notes.iter().any(|n| forget.split(',').any(|f| f == format!("{:?}", n.inst)));
        if let Some(bytes) = file.as_ref().filter(|_| !stale).and_then(|f| std::fs::read(f).ok()) {
            return bytes.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
        }
        let mut x = resample(&take.record(&trims), take.rate);
        trim(&mut x, take.rate);
        if let Some(file) = file {
            std::fs::write(file, x.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
        }
        x
    });

    // Level the layers.
    let (pieces, cues) = (pieces::all(), cues::all());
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
    let mut size = |layers: &[bank::Layer]| {
        let used = layers.iter().flat_map(|l| &l.cells).flatten().map(|c| c.0 as usize).filter(|&c| !std::mem::replace(&mut seen[c], true));
        used.map(|c| index.cells.get(c + 1).map_or(blob.len(), |n| n.at as usize) - index.cells[c].at as usize).sum::<usize>() / 1000
    };
    for p in &index.pieces {
        let layers: Vec<String> = p.layers.iter().map(|l| format!("{} {}", l.name, size(std::slice::from_ref(l)))).collect();
        println!("{:?}: {}", p.music, layers.join(", "));
    }
    println!("cues {}", index.cues.iter().map(|c| size(&c.layers)).sum::<usize>());
    println!("{} cells, {:.2} MB", session.takes.len(), blob.len() as f32 / 1e6);
    (index, blob)
}

#[test]
#[ignore = "rewrites assets/music, takes minutes"]
fn bake_score() {
    let dir = std::env::var("MUSIC_OUT").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/assets/music").into());
    let (index, blob) = bake();
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(Path::new(&dir).join("score.json"), serde_json::to_vec(&index).unwrap()).unwrap();
    std::fs::write(Path::new(&dir).join("cells.bin"), blob).unwrap();
}

#[test]
#[ignore = "prints how much there is to record"]
fn count_score() {
    let mut session = Session::default();
    draft(&mut session);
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
    println!("{:.0} s at the middle rate, {:.0} note-seconds", total.0, total.1);
}
// TEMP
#[test]
#[ignore]
fn bits() {
    use crate::{music::compose::score::Piece, types::Music};
    let trims = trims();
    for inst in Inst::ALL {
        let Some((bpm, meter, bars, line)) = band::check::phrase(inst) else { continue };
        let mut piece = Piece::new(Music::Explore, bpm, meter);
        let layer = piece.layer(Layer::new("x", 0.0));
        piece.section("x", &vec!["C"; bars as usize].join(" | ")).on(layer).line(inst, 0.72, 0, line);
        let beat = 60.0 / bpm;
        let mut take = Take { notes: piece.layers[layer].notes.clone(), beat, secs: (bars * meter) as f32 * beat, rate: Rate::Mid, lead: LEAD };
        let full = take.record(&trims);
        let out: Vec<String> = [Rate::Low, Rate::Mid].into_iter().map(|rate| {
            take.rate = rate;
            let mut x = resample(&full, rate);
            trim(&mut x, rate);
            let loud = loudness_lufs_gated(&[&x], rate.hz());
            let peak = x.iter().fold(1e-6f32, |m, v| m.max(v.abs()));
            let gain = 10f32.powf((REFERENCE - loud) / 20.0);
            let x: Vec<f32> = x.iter().map(|v| v * 0.8 / peak).collect();
            let bytes = encode(&x, Care { below: inst.purity(), quiet: 10f32.powf(-80.0 / 20.0) / (gain * peak / 0.8), hz: rate.hz() as f32 });
            let kbit = bytes.len() as f32 * 8.0 / (x.len() as f32 / rate.hz() as f32) / 1000.0;
            format!("{rate:?} loud {loud:.1} peak {:.1} dB, {kbit:.0} kbit/s", 20.0 * (peak * gain).log10())
        }).collect();
        // What a low rate loses.
        let low = { let (mut a, mut b) = (0.0f32, 0.0f32); let p = 1.0 - (-std::f32::consts::TAU * 5_000.0 / 48_000.0f32).exp(); let (mut all, mut hi) = (0.0f32, 0.0f32); for v in &full { a += p * (v - a); let h = v - a; b += p * (h - b); let h = h - b; all += v * v; hi += h * h; } 10.0 * (hi / all).log10() };
        println!("{inst:?} trim {:+.1} | {} | above 5k {low:.0} dB", 20.0 * trims[&inst].log10(), out.join(" | "));
    }
}
