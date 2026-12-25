//! Plays what the director asks for: decodes the running recordings and mixes them. Everything here runs inside the audio callback.
use super::{
    Shared,
    bank::{Bank, Rate},
    codec::Reader,
    director::{Director, MAX_LAYERS, Order},
    dsp::{Doubler, FRAMES, Hall, Limiter, SPAN, Veil, Wide},
};
use crate::types::Music;
use std::sync::{Arc, atomic::Ordering::Relaxed};

const MAX_VOICES: usize = 96;

/// A recording that sounds.
struct Voice {
    reader: Reader,
    rate: Rate,
    owner: u32,
    layer: usize,
    cue: bool,
    gain: f32,
    /// Level at the end of the last block, to go on from there without steps.
    level: f32,
    /// Extra level of a voice that was cut.
    cut: Option<f32>,
    /// Ticks until it starts.
    after: usize,
    left: f32,
    right: f32,
    hall: f32,
    wide: f32,
}

/// Left, right, hall send, width send.
type Buses<const N: usize> = [[f32; N]; 4];

/// The audio side of the score. Give it to the audio thread and call `fill` from there.
pub struct Player {
    shared: Arc<Shared>,
    director: Director,
    voices: Vec<Voice>,
    up: [Doubler; 6],
    hall: Hall,
    hall_secs: f32,
    wide: Wide,
    veil: Veil,
    limiter: Limiter,
    block: [f32; 2 * FRAMES],
    used: usize,
}

impl Player {
    pub(super) fn new(shared: Arc<Shared>) -> Self {
        Self {
            shared,
            director: Director::new(),
            voices: Vec::with_capacity(MAX_VOICES),
            up: std::array::from_fn(|_| Doubler::new()),
            hall: Hall::new(),
            hall_secs: 1.8,
            wide: Wide::new(),
            veil: Veil::default(),
            limiter: Limiter::new(),
            block: [0.0; 2 * FRAMES],
            used: 2 * FRAMES,
        }
    }

    /// Overwrites `out` with interleaved stereo at 48 kHz. Never locks, allocates or waits; silent until the score is loaded.
    pub fn fill(&mut self, out: &mut [f32]) {
        let mut at = 0;
        while at < out.len() {
            if self.used == self.block.len() {
                self.render();
                self.used = 0;
            }
            let n = (out.len() - at).min(self.block.len() - self.used);
            out[at..at + n].copy_from_slice(&self.block[self.used..self.used + n]);
            (at, self.used) = (at + n, self.used + n);
        }
    }

    /// Bytes behind the pointers of a player.
    #[cfg(test)]
    pub const MEMORY: usize = MAX_VOICES * size_of::<Voice>() + 4096 * 32;
    #[cfg(test)]
    pub fn voices(&self) -> usize {
        self.voices.len()
    }
    #[cfg(test)]
    pub fn director(&self) -> &Director {
        &self.director
    }

    fn render(&mut self) {
        let shared = self.shared.clone();
        let Some(bank) = shared.bank.get() else {
            self.block.fill(0.0);
            return;
        };
        let voices = &mut self.voices;
        self.director.step(bank, &shared.mood(), shared.take_stings(), |order| match order {
            Order::Cut { owner } => voices.iter_mut().filter(|v| v.owner == owner && v.cut.is_none()).for_each(|v| v.cut = Some(1.0)),
            Order::Play { owner, layer, cell, gain, after, from_cue, piece } => {
                if voices.len() == MAX_VOICES {
                    return;
                }
                let written = &from_cue.map_or(&bank.index.pieces[piece].layers, |c| &bank.index.cues[c].layers)[layer];
                let cell = &bank.index.cells[cell as usize];
                let angle = (written.pan + 1.0) * std::f32::consts::FRAC_PI_4;
                voices.push(Voice {
                    reader: Reader::new(cell),
                    rate: cell.rate,
                    owner,
                    layer,
                    cue: from_cue.is_some(),
                    gain: gain * cell.gain,
                    level: -1.0,
                    cut: None,
                    // Whole samples also at the lowest rate.
                    after: after & !1,
                    left: angle.cos(),
                    right: angle.sin(),
                    hall: written.hall,
                    wide: written.wide * std::f32::consts::FRAC_1_SQRT_2,
                });
            }
        });
        self.mix(bank);
    }

    fn mix(&mut self, bank: &Bank) {
        let mut low: Buses<{ SPAN / 2 }> = [[0.0; SPAN / 2]; 4];
        let mut mid: Buses<SPAN> = [[0.0; SPAN]; 4];
        let mut high: Buses<FRAMES> = [[0.0; FRAMES]; 4];
        // Levels of the layers of each deck.
        let mut decks = [(0u32, [0.0f32; MAX_LAYERS]); 8];
        for (d, slot) in self.director.decks.iter().zip(&mut decks) {
            slot.0 = d.id;
            for (l, level) in bank.index.pieces[d.piece].layers.iter().zip(&mut slot.1) {
                *level = self.director.level(l) * d.level * self.director.duck;
            }
        }
        for v in &mut self.voices {
            let base = if v.cue {
                self.director.bridges.iter().find(|b| b.id == v.owner).map(|b| b.level)
            } else {
                decks.iter().find(|d| d.0 == v.owner).map(|d| d.1[v.layer])
            };
            if let Some(cut) = &mut v.cut {
                *cut *= 0.955;
            }
            let Some(base) = base else {
                v.gain = 0.0;
                continue;
            };
            let to = base * v.gain * v.cut.unwrap_or(1.0);
            let from = if v.level < 0.0 { to } else { v.level };
            v.level = to;
            match v.rate {
                Rate::Low => v.play(&bank.blob, from, to, &mut low),
                Rate::Mid => v.play(&bank.blob, from, to, &mut mid),
                Rate::High => v.play(&bank.blob, from, to, &mut high),
            }
        }
        self.voices.retain(|v| !v.reader.done() && v.gain > 0.0 && v.cut.is_none_or(|c| c > 0.001));

        let [up_left, up_right, up_hall, up_wide, last_left, last_right] = &mut self.up;
        for ((up, low), mid) in [up_left, up_right, up_hall, up_wide].into_iter().zip(&low).zip(&mut mid) {
            up.add(low, mid);
        }
        let [left, right, hall, wide] = &mut mid;
        for (h, pair) in hall.iter_mut().zip(high[2].chunks_exact(2)) {
            *h += (pair[0] + pair[1]) * 0.5;
        }
        self.wide.add(wide, left, right);
        let temple = self.director.decks.last().is_some_and(|d| d.music == Music::Temple);
        self.hall_secs += (if temple { 3.4 } else { 2.0 } - self.hall_secs) * 0.003;
        self.hall.set_secs(self.hall_secs);
        self.hall.add(hall, left, right);
        let [out_left, out_right, ..] = &mut high;
        last_left.add(left, out_left);
        last_right.add(right, out_right);
        for ((frame, l), r) in self.block.chunks_exact_mut(2).zip(out_left).zip(out_right) {
            (frame[0], frame[1]) = (*l, *r);
        }
        self.veil.apply(&mut self.block, self.director.veil);
        self.limiter.swap(&mut self.block);
    }
}

impl Voice {
    fn play<const N: usize>(&mut self, blob: &[u8], from: f32, to: f32, buses: &mut Buses<N>) {
        let mut x = [0.0f32; N];
        self.reader.read(blob, &mut x[self.rate.samples(self.after)..]);
        self.after = 0;
        if from.max(to) < 1e-6 {
            return;
        }
        let slope = (to - from) / N as f32;
        for (i, x) in x.iter_mut().enumerate() {
            *x *= from + slope * i as f32;
        }
        for (bus, send) in buses.iter_mut().zip([self.left, self.right, self.hall, self.wide]) {
            if send != 0.0 {
                bus.iter_mut().zip(&x).for_each(|(b, x)| *b += x * send);
            }
        }
    }
}

impl Shared {
    fn take_stings(&self) -> impl Iterator<Item = super::Sting> + use<> {
        let bits = if self.stings.load(Relaxed) == 0 { 0 } else { self.stings.swap(0, Relaxed) };
        super::Sting::ALL.into_iter().filter(move |s| bits & (1 << *s as u32) != 0)
    }
}
