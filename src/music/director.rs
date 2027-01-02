//! Decides what to play: smooths the mood, picks the piece with plenty of hysteresis, and lays the bridges between pieces on the beat.
use super::{
    Mood, Sting, Theme,
    bank::{Axis, Layer, Moment, Piece, Shelf, Spot, TICKS},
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
/// Seconds in which the music of a level fades when she leaves it. The next one waits for that: their keys have nothing in common.
const LEAVE: f32 = 2.0;
/// As many beats as the bar has.
const BAR: f32 = f32::MAX;

/// A calm piece that nobody interrupts rests after this many rounds and seconds...
const ROUNDS: u32 = 2;
const PLAY: f32 = 240.0;
/// ...for about this long, in whole phrases of this many bars...
const REST: (f32, f32) = (20.0, 40.0);
const PHRASE: u32 = 4;
/// ...while the layers that stay step back to this level.
const HUSH: f32 = 0.5;

/// Pieces of the places she explores, which follow each other without ceremony.
fn calm(m: Music) -> bool {
    matches!(m, Music::Explore | Music::Temple)
}

/// Something to play, and the level it belongs to unless all levels share it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Track {
    theme: Option<Theme>,
    music: Music,
}
const SILENCE: Track = Track { theme: None, music: Music::None };

/// A piece on the turntable.
#[derive(Clone, Copy, Debug)]
pub struct Deck {
    pub id: u32,
    pub spot: Spot,
    track: Track,
    /// Bar that comes next, and when.
    bar: u32,
    next: f64,
    /// Bars since the start, for the layers that loop on their own.
    age: u32,
    pass: u32,
    pub level: f32,
    /// Seconds of the final fade once the piece has to go.
    leaving: Option<f32>,
    /// Bar where it began or came back, when that was, and the rounds since then.
    came: u32,
    since: u64,
    rounds: u32,
    /// Bars that are left of a rest.
    rest: Option<u32>,
    /// Level of what goes on during a rest.
    hush: f32,
}
impl Deck {
    pub fn music(&self) -> Music {
        self.track.music
    }
}

/// A cue that has been announced, sounds or rings out.
#[derive(Clone, Copy, Debug)]
pub struct Bridge {
    pub id: u32,
    pub cue: Spot,
    start: u64,
    fired: bool,
    pub level: f32,
    leaving: bool,
}

/// The next piece and the way there.
#[derive(Clone, Copy, Debug)]
struct Change {
    next: Track,
    /// The old piece ends here...
    out: u64,
    fade: f32,
    /// ...and the new one begins here.
    start: u64,
}

/// Where a layer is written.
#[derive(Clone, Copy, Debug)]
pub enum Source {
    Piece(Spot),
    Cue(Spot),
}

/// What the player has to do now.
#[derive(Clone, Copy, Debug)]
pub enum Order {
    /// Play a recording, `after` ticks into the block.
    Play { owner: u32, source: Source, layer: usize, cell: u32, gain: f32, after: usize },
    /// The deck jumped: what still sounds from its bars ends quickly. Layers that loop on their own go on.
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
    theme: Theme,
    place: Music,
    settle: f32,
    gems: (u8, u64),
    /// How often each music has begun in this level.
    plays: [u32; 8],
    rests: u32,
    /// Something is going on, which is no time to rest.
    stir: bool,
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
            theme: Theme::default(),
            place: Music::None,
            settle: 0.0,
            gems: (0, 0),
            plays: [0; 8],
            rests: 0,
            stir: false,
        }
    }

    /// One block: listens to the game and hands out orders.
    pub fn step(&mut self, shelf: &Shelf, mood: &Mood, stings: impl Iterator<Item = Sting>, mut order: impl FnMut(Order)) {
        if mood.theme != self.theme {
            self.travel(mood.theme);
        }
        self.follow(mood);
        for sting in stings {
            self.answer(shelf, sting, mood.scene);
        }
        let music = self.goal(mood);
        // Until the recordings of the level are there, silence is the next piece.
        let goal = if shelf.find(self.theme, music).is_some() { self.track(music) } else { SILENCE };
        if goal != self.heading() && self.now >= self.hold {
            match &mut self.change {
                // Already on the way to calmer music: only the place is another one.
                Some(change) if calm(change.next.music) && calm(goal.music) && change.next.theme == goal.theme => change.next = goal,
                _ => self.go(shelf, goal),
            }
        }
        self.turn(shelf, goal, mood.phase);
        self.play_decks(shelf, mood.phase, &mut order);
        self.play_bridges(shelf, &mut order);
        self.now += SPAN as u64;
    }

    /// Another level: nothing that happened before counts here.
    fn travel(&mut self, theme: Theme) {
        self.theme = theme;
        (self.fighting, self.doubt, self.truce) = (false, 0.0, 0);
        (self.place, self.settle, self.gems) = (Music::None, 0.0, (0, 0));
        (self.plays, self.rests) = ([0; 8], 0);
        self.bridges.iter_mut().for_each(|b| b.leaving = true);
        self.hold = self.now;
    }

    fn track(&self, music: Music) -> Track {
        Track { theme: if Theme::shares(music) { None } else { Some(self.theme) }, music }
    }
    /// Belongs to a level that she has left.
    fn foreign(&self, track: Track) -> bool {
        track.theme.is_some_and(|t| t != self.theme)
    }

    /// True while something plays from these recordings.
    pub fn uses(&self, bank: usize) -> bool {
        self.decks.iter().any(|d| d.spot.bank == bank) || self.bridges.iter().any(|b| b.cue.bank == bank)
    }

    /// The piece that is not on its way out.
    fn deck(&self) -> Option<&Deck> {
        self.decks.iter().find(|d| d.leaving.is_none())
    }

    /// The piece that plays, or the one on its way.
    fn heading(&self) -> Track {
        self.change.map(|c| c.next).or(self.deck().map(|d| d.track)).unwrap_or(SILENCE)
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
        // The music answers a menu with a veil, but she did nothing there.
        self.stir = mood.danger > 0.05 || mood.wonder > 0.05 || mood.peril > 0.15 || mood.wounded > 0.35;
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
    fn boundary(&self, shelf: &Shelf, beats: f32) -> u64 {
        let soon = self.now + SPAN as u64;
        let Some(d) = self.deck().filter(|_| beats > 0.0) else { return soon };
        let piece = shelf.piece(d.spot);
        let grid = piece.beat() * beats.min(piece.meter as f32) as f64;
        let ahead = d.next - soon as f64;
        // Counted back from the next bar line.
        (d.next - (ahead / grid).floor() * grid).max(soon as f64) as u64
    }

    /// Plans the way to another piece.
    fn go(&mut self, shelf: &Shelf, next: Track) {
        let from = self.deck().map(|d| d.track);
        // A bridge to somewhere else is no longer needed.
        if self.change.take().is_some() {
            self.bridges.iter_mut().for_each(|b| b.leaving = true);
            if from == Some(next) {
                return;
            }
        }
        let away = from.is_some_and(|f| self.foreign(f));
        let (moment, out, fade) = match (from.map(|f| f.music), next.music) {
            _ if away => (None, self.boundary(shelf, BAR), LEAVE),
            (_, Music::Combat | Music::Boss) => (Some(Moment::Pickup(next.music)), self.boundary(shelf, 1.0), 0.5),
            // Skirmishes come to an end all the time: no closing phrase, the drums just move away.
            (Some(Music::Combat), n) if calm(n) => (None, self.boundary(shelf, BAR), EBB),
            (Some(Music::Boss), n) if calm(n) => (Some(Moment::Release), self.boundary(shelf, BAR), 0.35),
            (Some(a), b) if calm(a) && calm(b) => (None, self.boundary(shelf, BAR), 1.4),
            (Some(_), Music::None) => (None, self.boundary(shelf, 0.0), 1.0),
            (Some(_), _) => (None, self.boundary(shelf, 1.0), 1.0),
            (None, _) => (None, self.boundary(shelf, 0.0), 1.0),
        };
        let key = |track: Track| shelf.find(self.theme, track.music).map(|s| shelf.piece(s).home);
        let home = if matches!(next.music, Music::Combat | Music::Boss) { key(next) } else { from.and_then(key) };
        let start = match moment.and_then(|m| shelf.answer(self.theme, m, home)) {
            Some(cue) => {
                self.announce(cue, out);
                out + shelf.cue(cue).len as u64
            }
            None if from.is_some_and(|f| f.music == Music::Combat) && calm(next.music) && !away => out + ticks(EBB_LEAD),
            None if next == SILENCE => out,
            None if away => out + ticks(LEAVE),
            None => out + self.echo(),
        };
        self.change = Some(Change { next, out, fade, start });
    }

    /// Ticks until the music of the last level, which is already fading, is out of the way.
    fn echo(&self) -> u64 {
        let left = |d: &Deck| (d.level / 0.05).ln().max(0.0) / 3.0 * d.leaving.unwrap_or(LEAVE);
        ticks(self.decks.iter().filter(|d| self.foreign(d.track)).map(left).fold(0.0, f32::max))
    }

    fn announce(&mut self, cue: Spot, start: u64) {
        if self.bridges.len() < self.bridges.capacity() {
            self.ids += 1;
            self.bridges.push(Bridge { id: self.ids, cue, start, fired: false, level: 1.0, leaving: false });
        }
    }

    fn answer(&mut self, shelf: &Shelf, sting: Sting, scene: Music) {
        let current = self.deck().map_or(Music::None, |d| d.music());
        let spot = self.deck().map(|d| d.spot).or_else(|| shelf.find(self.theme, scene));
        let home = spot.map(|s| shelf.piece(s).home);
        let moment = match sting {
            Sting::Gem => {
                let again = self.now < self.gems.1 + ticks(2.5) && self.gems.1 > 0;
                self.gems = (if again { (self.gems.0 + 1) % 4 } else { 0 }, self.now);
                Moment::Gem(self.gems.0)
            }
            other => Moment::Sting(other),
        };
        let Some(cue) = shelf.answer(self.theme, moment, home) else { return };
        let written = shelf.cue(cue);
        if self.now < self.hold && written.alone == 0 {
            return;
        }
        match sting {
            Sting::FightWon => {
                // It is the way out of the fight: the calm piece follows it.
                if matches!(current, Music::Combat | Music::Boss) {
                    let out = self.boundary(shelf, 1.0);
                    self.announce(cue, out);
                    (self.fighting, self.doubt) = (false, 0.0);
                    self.truce = self.now + ticks(4.0);
                    self.change = Some(Change { next: self.track(self.home()), out, fade: 0.25, start: out + written.len as u64 });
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
            _ => self.announce(cue, if written.grid > 0.0 { self.boundary(shelf, written.grid) } else { self.now }),
        }
    }

    /// Carries out the planned change when its time comes.
    fn turn(&mut self, shelf: &Shelf, goal: Track, phase: u8) {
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
        let next = if calm(change.next.music) { goal } else { change.next };
        let Some(spot) = shelf.find(self.theme, next.music) else { return };
        let written = shelf.piece(spot);
        let plays = &mut self.plays[next.music as usize % 8];
        let bar = match &written.loops[..] {
            [_] => written.entries[*plays as usize % written.entries.len()],
            loops => loops[(phase as usize).min(loops.len() - 1)].0,
        };
        self.ids += 1;
        if self.decks.len() == self.decks.capacity() {
            self.decks.remove(0);
        }
        self.decks.push(Deck {
            id: self.ids,
            spot,
            track: next,
            bar,
            next: change.start as f64,
            age: 0,
            pass: *plays,
            level: 1.0,
            leaving: None,
            came: bar,
            since: change.start,
            rounds: 0,
            rest: None,
            hush: 1.0,
        });
        *plays += 1;
    }

    fn play_decks(&mut self, shelf: &Shelf, phase: u8, order: &mut impl FnMut(Order)) {
        let end = (self.now + SPAN as u64) as f64;
        for d in &mut self.decks {
            d.hush += (if d.rest.is_some() { HUSH } else { 1.0 } - d.hush) * (BLOCK_SECS / 1.5);
            if let Some(fade) = d.leaving {
                d.level *= (-3.0 * BLOCK_SECS / fade).exp();
                continue;
            }
            if d.next >= end {
                continue;
            }
            let written = shelf.piece(d.spot);
            let current = match &written.loops[..] {
                [one] => *one,
                loops => loops[(phase as usize).min(loops.len() - 1)],
            };
            if let Some(left) = d.rest {
                if left == 0 || self.stir {
                    // It comes back somewhere else than last time.
                    d.came = written.returns.iter().copied().find(|&b| b > d.came).unwrap_or(written.returns[0]);
                    (d.bar, d.since, d.rounds, d.rest) = (d.came, self.now, 0, None);
                    if left > 0 {
                        order(Order::Cut { owner: d.id });
                    }
                } else {
                    d.rest = Some(left - 1);
                    // The layers that stay repeat the beginning.
                    if d.bar >= current.1 {
                        d.bar = current.0;
                    }
                }
            } else if d.bar >= current.1 {
                (d.bar, d.pass, d.rounds) = (current.0, d.pass + 1, d.rounds + 1);
                let tired = d.rounds >= ROUNDS && self.now >= d.since + ticks(PLAY);
                if tired && !self.stir && calm(d.music()) && written.returns.len() > 1 {
                    d.rest = Some(pause(written, self.rests) - 1);
                    self.rests += 1;
                }
            } else if written.loops.len() > 1 && d.bar < current.0 {
                d.bar = current.0;
                order(Order::Cut { owner: d.id });
            }
            let after = (d.next - self.now as f64).max(0.0) as usize;
            for (i, l) in written.layers.iter().enumerate() {
                let bar = if l.cycle > 0 { d.age % l.cycle } else { d.bar };
                let resting = d.rest.is_some() && l.cycle == 0 && !l.rest;
                if resting || bar % l.step != 0 || l.pass.is_some_and(|(n, of)| d.pass % of != n) {
                    continue;
                }
                if let Some(Some((cell, gain))) = l.cells.get((bar / l.step) as usize) {
                    order(Order::Play { owner: d.id, source: Source::Piece(d.spot), layer: i, cell: *cell, gain: *gain, after });
                }
            }
            (d.bar, d.age, d.next) = (d.bar + 1, d.age + 1, d.next + written.bar());
        }
        self.decks.retain(|d| d.level > 0.0005);
    }

    fn play_bridges(&mut self, shelf: &Shelf, order: &mut impl FnMut(Order)) {
        let end = self.now + SPAN as u64;
        let mut duck = 1.0f32;
        for b in &mut self.bridges {
            let written = shelf.cue(b.cue);
            if b.leaving {
                b.level *= (-3.0 * BLOCK_SECS / 0.3).exp();
            }
            if b.start < end && !b.fired {
                b.fired = true;
                let after = b.start.saturating_sub(self.now) as usize;
                for (i, l) in written.layers.iter().enumerate() {
                    if let (Some(Some((cell, gain))), false) = (l.cells.first(), b.leaving) {
                        order(Order::Play { owner: b.id, source: Source::Cue(b.cue), layer: i, cell: *cell, gain: *gain, after });
                    }
                }
            }
            if b.fired && !b.leaving && self.now < b.start + written.len as u64 * 3 / 5 {
                duck = duck.min(written.duck);
            }
        }
        let now = self.now;
        // Tails may ring for ten seconds after the written end.
        self.bridges.retain(|b| b.level > 0.0005 && now < b.start + shelf.cue(b.cue).len as u64 + ticks(10.0));
        self.duck += (duck - self.duck) * (BLOCK_SECS / if duck < self.duck { 0.05 } else { 0.45 });
    }

    /// Level that the mood gives to a layer.
    fn level(&self, layer: &Layer) -> f32 {
        let fade = |x: f32, from: f32, to: f32| {
            let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let axis = |a: Axis| self.axes[a as usize];
        layer.fades.iter().map(|f| fade(axis(f.0), f.1, f.2)).product()
    }
    /// Level of a layer of a deck.
    pub fn mix(&self, deck: &Deck, layer: &Layer) -> f32 {
        self.level(layer) * deck.level * if layer.rest { deck.hush } else { 1.0 }
    }
}

/// Bars of the next rest. They differ from one to the next.
fn pause(piece: &Piece, rests: u32) -> u32 {
    let phrase = piece.bar() as f32 / TICKS as f32 * PHRASE as f32;
    let (least, most) = ((REST.0 / phrase).ceil() as u32, (REST.1 / phrase).floor() as u32);
    PHRASE * (least + rests % (most.max(least) - least + 1)).max(1)
}

/// What the tests want to know.
#[cfg(test)]
impl Director {
    /// The piece that plays, or the one on its way.
    pub fn next(&self) -> Music {
        self.heading().music
    }
    pub fn playing(&self) -> Option<Music> {
        self.deck().map(|d| d.music())
    }
    /// Levels whose music is heard, also the ones that fade.
    pub fn heard(&self) -> Vec<Theme> {
        self.decks.iter().filter(|d| d.level > 0.05).filter_map(|d| d.track.theme).collect()
    }
    /// The bar that sounds.
    pub fn bar(&self) -> u32 {
        self.deck().map_or(0, |d| d.bar - 1)
    }
    pub fn resting(&self) -> bool {
        self.deck().is_some_and(|d| d.rest.is_some())
    }
    pub fn levels(&self, shelf: &Shelf) -> Vec<(String, f32)> {
        let layers = self.deck().map_or(&[][..], |d| &shelf.piece(d.spot).layers);
        layers.iter().map(|l| (l.name.clone(), self.level(l))).collect()
    }
}
