//! A player with its recordings already in memory, and a tape of what it played. Nothing here waits for a thread, so every run is the same.
use crate::music::{
    Mood, Score, Shared, Theme,
    bank::{Bank, ROOM, Shelf, TICKS},
    director::Director,
    dsp::SPAN,
    keeper::Parcel,
    player::Player,
};
use std::sync::{
    Arc, LazyLock, Mutex,
    atomic::Ordering::Relaxed,
    mpsc::{SyncSender, channel, sync_channel},
};

/// The recordings of the game, loaded once for all tests.
pub fn bank(part: super::Part) -> Option<Arc<Bank>> {
    static KNOWN: LazyLock<Mutex<Vec<(super::Part, Option<Arc<Bank>>)>>> = LazyLock::new(Default::default);
    let mut known = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, bank)) = known.iter().find(|k| k.0 == part) {
        return bank.clone();
    }
    let bank = crate::music::keeper::load(part).ok().map(Arc::new);
    known.push((part, bank.clone()));
    bank
}

pub struct Stage {
    pub score: Score,
    pub player: Player,
    pub tape: Vec<f32>,
    pub voices: usize,
    library: Vec<(Theme, Arc<Bank>)>,
    parcels: SyncSender<Parcel>,
    here: Option<Theme>,
}
impl Stage {
    /// With the recordings of the game.
    pub fn new() -> Self {
        let themes = Theme::ALL.into_iter().filter_map(|t| bank(Some(t)).map(|b| (t, b)));
        Self::with(bank(None).expect("assets/music/score.json"), themes.collect())
    }
    pub fn with(common: Arc<Bank>, library: Vec<(Theme, Arc<Bank>)>) -> Self {
        let shared = Arc::new(Shared::default());
        let (parcels, inbox) = sync_channel(2 * ROOM);
        parcels.send((None, common)).unwrap();
        // Nobody reads the orders: `run` delivers by itself.
        let score = Score { shared: shared.clone(), orders: channel().0 };
        Self { score, player: Player::new(shared, inbox), tape: vec![], voices: 0, library, parcels, here: None }
    }
    /// Plays on for some seconds and gives back that stretch. The recordings of a new level are there at once.
    pub fn run(&mut self, secs: f32, mood: Mood) -> &[f32] {
        if self.here != Some(mood.theme) {
            self.deliver(mood.theme);
        }
        self.run_as_it_is(secs, mood)
    }
    /// The same while the recordings are still on their way.
    pub fn run_as_it_is(&mut self, secs: f32, mood: Mood) -> &[f32] {
        self.score.set_mood(mood);
        let start = self.tape.len();
        self.tape.resize(start + (secs * 48_000.0) as usize * 2, 0.0);
        for chunk in self.tape[start..].chunks_mut(960) {
            self.player.fill(chunk);
            self.voices = self.voices.max(self.player.voices());
        }
        &self.tape[start..]
    }
    pub fn deliver(&mut self, theme: Theme) {
        self.here = Some(theme);
        self.score.shared.mood.store(Mood { theme, ..self.score.shared.mood() }.pack(), Relaxed);
        // Like the keeper: a level without recordings still has the shared ones.
        let bank = self.library.iter().find(|k| k.0 == theme).map_or_else(Default::default, |k| k.1.clone());
        self.parcels.send((Some(theme), bank)).unwrap();
    }
    pub fn director(&self) -> &Director {
        self.player.director()
    }
}

/// The director alone, without sound: an hour of music takes a moment, and what it follows need not be recorded.
pub struct Desk {
    pub director: Director,
    pub shelf: Shelf,
    /// Seconds since the beginning.
    pub now: f32,
}
impl Desk {
    /// With these levels as they are written.
    pub fn new(themes: &[Theme]) -> Self {
        let paper = |part| {
            let (pieces, _) = super::written(part);
            let index = super::bake::draft(&mut Default::default(), &pieces, &super::cues(part, &pieces));
            Arc::new(Bank { index, blob: vec![] })
        };
        let mut shelf = Shelf::default();
        shelf.put(None, paper(None), themes[0]);
        themes.iter().for_each(|&t| shelf.put(Some(t), paper(Some(t)), t));
        Self { director: Director::new(), shelf, now: 0.0 }
    }
    /// Goes on for some seconds, or until `done`. True if that came to pass.
    pub fn run(&mut self, secs: f32, mood: Mood, done: impl Fn(&Director) -> bool) -> bool {
        const BLOCK: f32 = SPAN as f32 / TICKS as f32;
        for _ in 0..(secs / BLOCK) as usize {
            self.director.step(&self.shelf, &mood, std::iter::empty(), |_| {});
            self.now += BLOCK;
            if done(&self.director) {
                return true;
            }
        }
        false
    }
}
