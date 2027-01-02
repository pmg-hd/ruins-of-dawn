//! Whoever hears five seconds should know in which level she is: compares the tunes of the levels with each other.
use super::{
    band::Inst,
    score::{Note, Piece},
    themes,
};
use crate::{music::Theme, types::Music};
use std::collections::{HashMap, HashSet};

/// Share of `a` and `b` that is the same, for two histograms that add up to 1.
fn common<const N: usize>(a: &[f32; N], b: &[f32; N]) -> f32 {
    a.iter().zip(b).map(|(a, b)| a.min(*b)).sum()
}
fn histogram<const N: usize>(places: impl Iterator<Item = (usize, f32)>) -> [f32; N] {
    let mut h = [0.0; N];
    places.for_each(|(i, w)| h[i.min(N - 1)] += w);
    let sum = h.iter().sum::<f32>().max(1e-6);
    h.map(|x| x / sum)
}

/// What the ear keeps of a piece.
struct Portrait {
    meter: u32,
    /// Seconds per bar.
    bar: f32,
    /// How long each note sounds, counted from the tonic.
    mode: [f32; 12],
    lead: Inst,
    /// Steps and leaps of the tune, an octave down to an octave up.
    steps: [f32; 25],
    /// Distances between its notes: how many times longer than the shortest usual one, in halves of an octave.
    rhythm: [f32; 12],
    /// Every run of five notes, free of key and tempo.
    turns: HashSet<Vec<i32>>,
}
impl Portrait {
    fn of(p: &Piece) -> Self {
        let tonal = p.layers.iter().filter(|l| l.cycle == 0).flat_map(|l| &l.notes).filter(|n| !n.inst.is_drum());
        let mode = histogram(tonal.map(|n| ((n.key + 12 - p.home.tonic) as usize % 12, n.len)));
        let tunes: Vec<Vec<&Note>> = p.layers.iter().filter(|l| l.melody && l.twin.is_none()).map(|l| top(&l.notes)).collect();
        let mut time: HashMap<Inst, f32> = HashMap::new();
        tunes.iter().flatten().for_each(|n| *time.entry(n.inst).or_default() += n.len);
        let lead = time.into_iter().max_by(|a, b| a.1.total_cmp(&b.1).then((b.0 as u8).cmp(&(a.0 as u8)))).expect("a layer marked as melody").0;
        let pairs = || tunes.iter().flat_map(|t| t.windows(2)).filter(|w| w[1].at - w[0].at <= 2.0 * p.meter as f32);
        let mut gaps: Vec<f32> = pairs().map(|w| w[1].at - w[0].at).collect();
        gaps.sort_by(f32::total_cmp);
        let unit = gaps.get(gaps.len() / 10).copied().unwrap_or(1.0);
        let length = |w: &[&Note]| ((w[1].at - w[0].at) / unit).log2() * 2.0;
        let interval = |w: &[&Note]| w[1].key as i32 - w[0].key as i32;
        // Relative to the first of them, so that a tune at half speed is still the same.
        let turn = |w: &[&Note]| {
            let first = length(&w[..2]);
            w.windows(2).flat_map(|p| [interval(p), (length(p) - first).round() as i32]).collect::<Vec<i32>>()
        };
        Self {
            meter: p.meter,
            bar: p.beat_secs() * p.meter as f32,
            mode,
            lead,
            steps: histogram(pairs().map(|w| ((interval(w).clamp(-12, 12) + 12) as usize, 1.0))),
            rhythm: histogram(pairs().map(|w| (length(w).round().max(0.0) as usize, 1.0))),
            turns: tunes.iter().flat_map(|t| t.windows(5)).map(turn).collect(),
        }
    }

    /// What two pieces have in common, by name, and the share of the turns of the shorter tune that the other one also has.
    fn compare(&self, other: &Self) -> (Vec<&'static str>, f32) {
        let near = |a: f32, b: f32, by: f32| (a / b).max(b / a) < 1.0 + by;
        let alike = [
            ("metre", self.meter == other.meter),
            ("tempo", near(self.bar / self.meter as f32, other.bar / other.meter as f32, 0.12) || near(self.bar, other.bar, 0.08)),
            ("mode", common(&self.mode, &other.mode) > 0.78),
            ("lead", self.lead == other.lead),
            ("steps", common(&self.steps, &other.steps) > 0.72),
            ("rhythm", common(&self.rhythm, &other.rhythm) > 0.80),
        ];
        let quoted = self.turns.intersection(&other.turns).count() as f32 / self.turns.len().min(other.turns.len()).max(1) as f32;
        (alike.into_iter().filter(|a| a.1).map(|a| a.0).collect(), quoted)
    }
}

/// The highest of the notes that start together, one after the other.
fn top(notes: &[Note]) -> Vec<&Note> {
    let mut out: Vec<&Note> = vec![];
    for n in notes {
        match out.last_mut() {
            Some(last) if n.at - last.at < 0.05 => *last = n,
            _ => out.push(n),
        }
    }
    out
}

/// Why two levels would be taken for each other.
fn mistaken(a: &Portrait, b: &Portrait) -> Option<String> {
    let (alike, quoted) = a.compare(b);
    let frame = ["metre", "tempo", "mode", "lead"].iter().all(|f| alike.contains(f));
    (frame || alike.len() > 4 || quoted > 0.20).then(|| format!("the same {}; {:.0}% of the turns", alike.join(", "), quoted * 100.0))
}

fn piece(theme: Theme, music: Music) -> Piece {
    themes::of(theme).pieces.into_iter().find(|p| p.music == music).expect("every level has an Explore, a Temple and a Combat")
}

#[test]
fn no_level_sounds_like_another() {
    let mut bad = vec![];
    for music in [Music::Explore, Music::Temple, Music::Combat] {
        let known: Vec<(Theme, Portrait)> =
            Theme::ALL.into_iter().filter(|&t| themes::of(t).written).map(|t| (t, Portrait::of(&piece(t, music)))).collect();
        println!("{music:?}");
        for (i, (a, pa)) in known.iter().enumerate() {
            let modes = pa.mode.map(|m| (m * 100.0).round() as i32);
            println!("  {:<11} {}/bar of {:.2} s, {:?}, mode {modes:?}, {} turns", a.name(), pa.meter, pa.bar, pa.lead, pa.turns.len());
            for (b, pb) in &known[..i] {
                let (alike, quoted) = pa.compare(pb);
                println!("      {:<11} {:<36} {:>3.0}%", b.name(), alike.join(" "), quoted * 100.0);
                // The sky hears Marenza from above.
                let family = matches!((a, b), (Theme::Orrery, Theme::Harbour) | (Theme::Harbour, Theme::Orrery));
                if let Some(why) = mistaken(pa, pb).filter(|_| !family) {
                    bad.push(format!("{} and {}, {music:?}: {why}", a.name(), b.name()));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn a_disguise_is_seen_through() {
    let plain = Portrait::of(&piece(Theme::Harbour, Music::Explore));
    // Another key, and everything twice as fast.
    let mut moved = piece(Theme::Harbour, Music::Explore);
    moved.transpose(3);
    moved.bpm *= 2.0;
    assert!(mistaken(&plain, &Portrait::of(&moved)).is_some());
    // Another metre, tempo and instrument do not hide the tune.
    moved.meter = 4;
    for l in &mut moved.layers {
        for n in &mut l.notes {
            n.at *= 4.0 / 3.0;
            n.inst = if n.inst == Inst::Flute || n.inst == Inst::Piano { Inst::Celesta } else { n.inst };
        }
    }
    let (alike, quoted) = plain.compare(&Portrait::of(&moved));
    assert!(!alike.contains(&"metre") && !alike.contains(&"lead") && quoted > 0.9, "{alike:?} {quoted}");
    // And a piece that is really another one passes.
    assert_eq!(mistaken(&plain, &Portrait::of(&piece(Theme::Harbour, Music::Temple))), None);
}
