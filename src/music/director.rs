//! Decides what to play: smooths the mood, picks the piece with plenty of hysteresis, and lays the bridges between pieces on the beat.
use super::{
    Mood, Sting,
    bank::{Axis, Bank, Home, Layer, Moment, TICKS},
    dsp::SPAN,
};
use crate::types::Music;

pub const MAX_LAYERS: usize = 32;
const BLOCK_SECS: f32 = SPAN as f32 / TICKS as f32;
const fn ticks(secs: f32) -> u64 {
    (secs * TICKS as f32) as u64
}

/// Seconds without a fight before the fight music lets go. Until then it only thins out, so that one skirmish leads into the next.
const LULL: f32 = 6.0;
/// Seconds in which it fades under the calm piece, and how late that one comes in.
const EBB: f32 = 2.6;
const EBB_LEAD: f32 = 1.4;
/// Seconds in another place before the music follows.
const SETTLE: f32 = 1.5;

/// Pieces of the places she explores, which follow each other without ceremony.
fn calm(m: Music) -> bool {
    matches!(m, Music::Explore | Music::Temple)
}

/// A piece on the turntable.
#[derive(Clone, Copy, Debug)]
pub struct Deck {
    pub id: u32,
    pub piece: usize,
    pub music: Music,
    /// Bar that comes next, and when.
    bar: u32,
    next: f64,
    /// Bars since the start, for the layers that loop on their own.
    age: u32,
    pass: u32,
    pub level: f32,
    /// Seconds of the final fade once the piece has to go.
    leaving: Option<f32>,
}

/// A cue that has been announced, sounds or rings out.
#[derive(Clone, Copy, Debug)]
pub struct Bridge {
    pub id: u32,
    pub cue: usize,
    start: u64,
    fired: bool,
    pub level: f32,
    leaving: bool,
}

/// The next piece and the way there.
#[derive(Clone, Copy, Debug)]
struct Change {
    next: Music,
    /// The old piece ends here...
    out: u64,
    fade: f32,
    /// ...and the new one begins here.
    start: u64,
}

/// What the player has to do now.
#[derive(Clone, Copy, Debug)]
pub enum Order {
    /// Play a recording, `after` ticks into the block.
    Play { owner: u32, layer: usize, cell: u32, gain: f32, after: usize, from_cue: Option<usize>, piece: usize },
    /// The deck jumped: what still sounds from it ends quickly.
    Cut { owner: u32 },
}

pub struct Director {
    now: u64,
    ids: u32,
    axes: [f32; 5],
    wonder_hold: f32,
    pub veil: f32,
    /// Gain of the pieces under the cues.
    pub duck: f32,
    pub decks: Vec<Deck>,
    pub bridges: Vec<Bridge>,
    change: Option<Change>,
    /// Nothing starts before this, because a cue has the stage.
    hold: u64,
    /// After a victory the last enemies may take a moment to leave the stage: no fight begins before this.
    truce: u64,
    fighting: bool,
    /// Seconds that the opposite of the current state has lasted.
    doubt: f32,
    place: Music,
    settle: f32,
    gems: (u8, u64),
    plays: [u32; 8],
}

impl Director {
    pub fn new() -> Self {
        Self {
            now: 0,
            ids: 0,
            axes: [0.0; 5],
            wonder_hold: 0.0,
            veil: 0.0,
            duck: 1.0,
            decks: Vec::with_capacity(8),
            bridges: Vec::with_capacity(16),
            change: None,
            hold: 0,
            truce: 0,
            fighting: false,
            doubt: 0.0,
            place: Music::None,
            settle: 0.0,
            gems: (0, 0),
            plays: [0; 8],
        }
    }

    /// One block: listens to the game and hands out orders.
    pub fn step(&mut self, bank: &Bank, mood: &Mood, stings: impl Iterator<Item = Sting>, mut order: impl FnMut(Order)) {
        self.follow(mood);
        for sting in stings {
            self.answer(bank, sting, mood.scene);
        }
        let goal = self.goal(mood);
        if goal != self.heading() && self.now >= self.hold {
            match &mut self.change {
                // Already on the way to calmer music: only the place is another one.
                Some(change) if calm(change.next) && calm(goal) => change.next = goal,
                _ => self.go(bank, goal),
            }
        }
        self.turn(bank, goal, mood.phase);
        self.play_decks(bank, mood.phase, &mut order);
        self.play_bridges(bank, &mut order);
        self.now += SPAN as u64;
    }

    /// The piece that is not on its way out.
    fn deck(&self) -> Option<&Deck> {
        self.decks.iter().find(|d| d.leaving.is_none())
    }

    /// The piece that plays, or the one on its way.
    pub fn heading(&self) -> Music {
        self.change.map(|c| c.next).or(self.deck().map(|d| d.music)).unwrap_or(Music::None)
    }

    fn follow(&mut self, mood: &Mood) {
        let targets = [mood.motion, mood.danger, mood.peril, mood.wounded, mood.wonder];
        // Seconds to rise and to fall.
        const PACE: [(f32, f32); 5] = [(0.9, 2.2), (0.25, 2.5), (0.5, 1.2), (0.6, 2.0), (0.5, 2.5)];
        self.wonder_hold = if mood.wonder > self.axes[4] { 3.0 } else { self.wonder_hold - BLOCK_SECS };
        for (i, ((axis, target), (up, down))) in self.axes.iter_mut().zip(targets).zip(PACE).enumerate() {
            let target = target.clamp(0.0, 1.0);
            if i == 4 && target < *axis && self.wonder_hold > 0.0 {
                continue;
            }
            *axis += (target - *axis) * (BLOCK_SECS / if target > *axis { up } else { down });
        }
        self.veil += (mood.muffled as u8 as f32 - self.veil) * (BLOCK_SECS / 0.18);
    }

    /// The piece that the situation asks for, after hysteresis.
    fn goal(&mut self, mood: &Mood) -> Music {
        if self.now < self.truce && matches!(mood.scene, Music::Combat | Music::Boss) {
            return self.home();
        }
        if !matches!(mood.scene, Music::Explore | Music::Temple | Music::Combat) {
            (self.fighting, self.doubt, self.place) = (false, 0.0, Music::None);
            return mood.scene;
        }
        let fight = mood.scene == Music::Combat;
        let changes = if self.fighting { !fight && mood.danger < 0.25 } else { fight || mood.danger > 0.55 };
        self.doubt = if changes { self.doubt + BLOCK_SECS } else { 0.0 };
        if self.doubt > if self.fighting { LULL } else { 0.25 } {
            (self.fighting, self.doubt) = (!self.fighting, 0.0);
        }
        // Doors are crossed back and forth: the music follows once she stays.
        self.settle = if fight || mood.scene == self.place { 0.0 } else { self.settle + BLOCK_SECS };
        if !fight && (self.settle > SETTLE || self.fighting || self.place == Music::None) {
            (self.place, self.settle) = (mood.scene, 0.0);
        }
        if self.fighting { Music::Combat } else { self.home() }
    }

    /// The calm piece of the place where she is.
    fn home(&self) -> Music {
        if self.place == Music::None { Music::Explore } else { self.place }
    }

    /// First multiple of `beats` of the current piece that is still ahead.
    fn boundary(&self, bank: &Bank, beats: f32) -> u64 {
        let soon = self.now + SPAN as u64;
        let Some(d) = self.deck().filter(|_| beats > 0.0) else { return soon };
        let piece = &bank.index.pieces[d.piece];
        let grid = piece.beat() * beats.min(piece.meter as f32) as f64;
        let ahead = d.next - soon as f64;
        // Counted back from the next bar line.
        (d.next - (ahead / grid).floor() * grid).max(soon as f64) as u64
    }

    /// Plans the way to another piece.
    fn go(&mut self, bank: &Bank, next: Music) {
        let from = self.deck().map(|d| d.music);
        // A bridge to somewhere else is no longer needed.
        if self.change.take().is_some() {
            self.bridges.iter_mut().for_each(|b| b.leaving = true);
            if from == Some(next) {
                return;
            }
        }
        let (moment, out, fade) = match (from, next) {
            (_, Music::Combat | Music::Boss) => (Some(Moment::Pickup(next)), self.boundary(bank, 1.0), 0.5),
            // Skirmishes come to an end all the time: no closing phrase, the drums just move away.
            (Some(Music::Combat), n) if calm(n) => (None, self.boundary(bank, 4.0), EBB),
            (Some(Music::Boss), n) if calm(n) => (Some(Moment::Release), self.boundary(bank, 4.0), 0.35),
            (Some(a), b) if calm(a) && calm(b) => (None, self.boundary(bank, 4.0), 1.4),
            (Some(_), Music::None) => (None, self.boundary(bank, 0.0), 1.0),
            (Some(_), _) => (None, self.boundary(bank, 1.0), 1.0),
            (None, _) => (None, self.boundary(bank, 0.0), 1.0),
        };
        let home = Home::of(if next == Music::Combat || next == Music::Boss { next } else { from.unwrap_or(next) });
        let start = match moment.and_then(|m| bank.cue(m, home)) {
            Some(cue) => {
                self.announce(cue, out);
                out + bank.index.cues[cue].len as u64
            }
            None if from == Some(Music::Combat) && calm(next) => out + ticks(EBB_LEAD),
            None => out,
        };
        self.change = Some(Change { next, out, fade, start });
    }

    fn announce(&mut self, cue: usize, start: u64) {
        if self.bridges.len() < self.bridges.capacity() {
            self.ids += 1;
            self.bridges.push(Bridge { id: self.ids, cue, start, fired: false, level: 1.0, leaving: false });
        }
    }

    fn answer(&mut self, bank: &Bank, sting: Sting, scene: Music) {
        let current = self.deck().map_or(Music::None, |d| d.music);
        let home = Home::of(if current == Music::None { scene } else { current });
        let moment = match sting {
            Sting::Gem => {
                let again = self.now < self.gems.1 + ticks(2.5) && self.gems.1 > 0;
                self.gems = (if again { (self.gems.0 + 1) % 4 } else { 0 }, self.now);
                Moment::Gem(self.gems.0)
            }
            other => Moment::Sting(other),
        };
        let Some(cue) = bank.cue(moment, home) else { return };
        let written = &bank.index.cues[cue];
        if self.now < self.hold && written.alone == 0 {
            return;
        }
        match sting {
            Sting::FightWon => {
                // It is the way out of the fight: the calm piece follows it.
                if matches!(current, Music::Combat | Music::Boss) {
                    let out = self.boundary(bank, 1.0);
                    self.announce(cue, out);
                    (self.fighting, self.doubt) = (false, 0.0);
                    self.truce = self.now + ticks(4.0);
                    self.change = Some(Change { next: self.home(), out, fade: 0.25, start: out + written.len as u64 });
                }
            }
            Sting::Death | Sting::Relic => {
                self.bridges.iter_mut().for_each(|b| b.leaving = true);
                self.decks.iter_mut().for_each(|d| d.leaving = Some(0.2));
                self.change = None;
                self.hold = self.now + written.alone as u64;
                (self.fighting, self.doubt) = (false, 0.0);
                self.announce(cue, self.now);
            }
            _ => self.announce(cue, if written.grid > 0.0 { self.boundary(bank, written.grid) } else { self.now }),
        }
    }

    /// Carries out the planned change when its time comes.
    fn turn(&mut self, bank: &Bank, goal: Music, phase: u8) {
        let end = self.now + SPAN as u64;
        let Some(change) = self.change else { return };
        if change.out < end {
            for d in &mut self.decks {
                d.leaving = d.leaving.or(Some(change.fade));
            }
        }
        if change.start >= end {
            return;
        }
        self.change = None;
        // The situation may have moved on during a long bridge.
        let next = if calm(change.next) { goal } else { change.next };
        let Some(piece) = bank.piece(next) else { return };
        let written = &bank.index.pieces[piece];
        let plays = &mut self.plays[next as usize % 8];
        let bar = match &written.loops[..] {
            [_] => written.entries[*plays as usize % written.entries.len()],
            loops => loops[(phase as usize).min(loops.len() - 1)].0,
        };
        self.ids += 1;
        if self.decks.len() == self.decks.capacity() {
            self.decks.remove(0);
        }
        self.decks.push(Deck { id: self.ids, piece, music: next, bar, next: change.start as f64, age: 0, pass: *plays, level: 1.0, leaving: None });
        *plays += 1;
    }

    fn play_decks(&mut self, bank: &Bank, phase: u8, order: &mut impl FnMut(Order)) {
        let end = (self.now + SPAN as u64) as f64;
        for d in &mut self.decks {
            if let Some(fade) = d.leaving {
                d.level *= (-3.0 * BLOCK_SECS / fade).exp();
                continue;
            }
            if d.next >= end {
                continue;
            }
            let written = &bank.index.pieces[d.piece];
            let current = match &written.loops[..] {
                [one] => *one,
                loops => loops[(phase as usize).min(loops.len() - 1)],
            };
            if d.bar >= current.1 {
                (d.bar, d.pass) = (current.0, d.pass + 1);
            } else if written.loops.len() > 1 && d.bar < current.0 {
                d.bar = current.0;
                order(Order::Cut { owner: d.id });
            }
            let after = (d.next - self.now as f64).max(0.0) as usize;
            for (i, l) in written.layers.iter().enumerate() {
                let bar = if l.cycle > 0 { d.age % l.cycle } else { d.bar };
                if bar % l.step != 0 || l.pass.is_some_and(|(n, of)| d.pass % of != n) {
                    continue;
                }
                if let Some(Some((cell, gain))) = l.cells.get((bar / l.step) as usize) {
                    order(Order::Play { owner: d.id, layer: i, cell: *cell, gain: *gain, after, from_cue: None, piece: d.piece });
                }
            }
            (d.bar, d.age, d.next) = (d.bar + 1, d.age + 1, d.next + written.bar());
        }
        self.decks.retain(|d| d.level > 0.0005);
    }

    fn play_bridges(&mut self, bank: &Bank, order: &mut impl FnMut(Order)) {
        let end = self.now + SPAN as u64;
        let mut duck = 1.0f32;
        for b in &mut self.bridges {
            let written = &bank.index.cues[b.cue];
            if b.leaving {
                b.level *= (-3.0 * BLOCK_SECS / 0.3).exp();
            }
            if b.start < end && !b.fired {
                b.fired = true;
                let after = b.start.saturating_sub(self.now) as usize;
                for (i, l) in written.layers.iter().enumerate() {
                    if let (Some(Some((cell, gain))), false) = (l.cells.first(), b.leaving) {
                        order(Order::Play { owner: b.id, layer: i, cell: *cell, gain: *gain, after, from_cue: Some(b.cue), piece: 0 });
                    }
                }
            }
            if b.fired && !b.leaving && self.now < b.start + written.len as u64 * 3 / 5 {
                duck = duck.min(written.duck);
            }
        }
        let now = self.now;
        // Tails may ring for ten seconds after the written end.
        self.bridges.retain(|b| b.level > 0.0005 && now < b.start + bank.index.cues[b.cue].len as u64 + ticks(10.0));
        self.duck += (duck - self.duck) * (BLOCK_SECS / if duck < self.duck { 0.05 } else { 0.45 });
    }

    /// Level that the mood gives to a layer.
    pub fn level(&self, layer: &Layer) -> f32 {
        let fade = |x: f32, from: f32, to: f32| {
            let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let axis = |a: Axis| self.axes[a as usize];
        layer.fades.iter().map(|f| fade(axis(f.0), f.1, f.2)).product()
    }
}

/// What the tests want to know.
#[cfg(test)]
impl Director {
    pub fn playing(&self) -> Option<Music> {
        self.deck().map(|d| d.music)
    }
    /// The bar that sounds.
    pub fn bar(&self) -> u32 {
        self.deck().map_or(0, |d| d.bar - 1)
    }
    pub fn levels(&self, bank: &Bank) -> Vec<(String, f32)> {
        let layers = self.deck().map_or(&[][..], |d| &bank.index.pieces[d.piece].layers);
        layers.iter().map(|l| (l.name.clone(), self.level(l))).collect()
    }
}
