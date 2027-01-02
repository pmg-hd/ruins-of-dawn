//! Loads the recordings of the level on a thread of its own and frees the old ones, so that the audio thread never has to.
//!
//! The keeper holds on to everything that it hands out. The audio thread only lets go of its copy, and what nobody else holds is freed here.
use super::{
    Player, Score, Shared, Theme,
    bank::{Bank, ROOM},
    codec,
};
use std::{
    sync::{
        Arc,
        atomic::Ordering::Release,
        mpsc::{Receiver, RecvTimeoutError, SyncSender, channel, sync_channel},
    },
    time::Duration,
};

/// Recordings on their way to the audio thread: of a level, or those that all share.
pub type Parcel = (Option<Theme>, Arc<Bank>);

/// How often the keeper looks for recordings that are no longer in use.
const ROUND: Duration = Duration::from_millis(200);

pub fn load(theme: Option<Theme>) -> Result<Bank, String> {
    let (index, blob) = match theme {
        Some(t) => (format!("music/{}.json", t.name()), format!("music/{}.bin", t.name())),
        None => ("music/score.json".into(), "music/cells.bin".into()),
    };
    if !crate::assets::exists(&index) {
        return Err(format!("{index} is missing"));
    }
    Bank::parse(crate::assets::load(&index), crate::assets::load(&blob))
}

pub struct Keeper<L> {
    shared: Arc<Shared>,
    orders: Receiver<Theme>,
    out: SyncSender<Parcel>,
    load: L,
    kept: Vec<(Theme, Arc<Bank>)>,
}

/// A score, its player and the keeper between them, which still has to `run` somewhere.
pub fn connect<L: Fn(Option<Theme>) -> Result<Bank, String>>(load: L) -> (Score, Player, Keeper<L>) {
    let shared = Arc::new(Shared::default());
    let (orders, inbox) = channel();
    let (out, parcels) = sync_channel(2 * ROOM);
    let keeper = Keeper { shared: shared.clone(), orders: inbox, out, load, kept: vec![] };
    (Score { shared: shared.clone(), orders }, Player::new(shared, parcels), keeper)
}

impl<L: Fn(Option<Theme>) -> Result<Bank, String>> Keeper<L> {
    /// Works until the game drops its side of the score.
    pub fn run(mut self) {
        codec::warm_up();
        self.send((None, self.get(None)));
        self.shared.open.store(true, Release);
        let mut wanted = None;
        loop {
            // There is nothing to wait for but orders, unless an old level is still fading.
            let idle = wanted.is_none() && self.kept.len() < 2;
            let order = if idle { self.orders.recv().map_err(RecvTimeoutError::from) } else { self.orders.recv_timeout(ROUND) };
            match order {
                Ok(theme) => wanted = Some(theme),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
            // Who leafs through the levels only needs the last one.
            wanted = self.orders.try_iter().last().or(wanted);
            self.kept.retain(|k| Arc::strong_count(&k.1) > 1);
            if let Some(theme) = wanted && self.deliver(theme) {
                self.shared.settled.store(theme as u8 + 1, Release);
                wanted = None;
            }
        }
    }

    /// False while there is no room for another level.
    fn deliver(&mut self, theme: Theme) -> bool {
        let bank = match self.kept.iter().find(|k| k.0 == theme) {
            Some(known) => known.1.clone(),
            None if self.kept.len() == ROOM => return false,
            None => {
                let bank = self.get(Some(theme));
                self.kept.push((theme, bank.clone()));
                bank
            }
        };
        self.send((Some(theme), bank));
        true
    }

    /// Without its own recordings a level still has the shared ones.
    fn get(&self, theme: Option<Theme>) -> Arc<Bank> {
        Arc::new((self.load)(theme).unwrap_or_else(|e| {
            log::error!("the game goes on without some of its music: {e}");
            Bank::default()
        }))
    }

    fn send(&self, mut parcel: Parcel) {
        use std::sync::mpsc::TrySendError;
        // Waiting inside the channel would make the audio thread wake this one up.
        while let Err(TrySendError::Full(back)) = self.out.try_send(parcel) {
            parcel = back;
            std::thread::sleep(ROUND);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        music::{Mood, bank::Index},
        types::Music,
    };
    use std::{sync::Mutex, time::Instant};

    /// Waits for something that another thread does.
    fn soon(what: &str, mut done: impl FnMut() -> bool) {
        let start = Instant::now();
        while !done() {
            assert!(start.elapsed() < Duration::from_secs(20), "{what}");
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    #[test]
    fn levels_come_and_go_within_a_fixed_memory() {
        let loaded = Arc::new(Mutex::new(vec![]));
        let log = loaded.clone();
        let (score, mut player, keeper) = connect(move |theme| {
            log.lock().unwrap().push(theme);
            if theme == Some(Theme::Mine) { Err("nobody has written it".into()) } else { Ok(Bank { index: Index::default(), blob: vec![0; 9] }) }
        });
        let thread = std::thread::spawn(|| keeper.run());
        let mut seen = vec![];
        let mut block = [0.0; 1024];
        let go = |theme| score.set_mood(Mood { theme, scene: Music::Explore, ..Mood::default() });
        assert!(!score.ready());
        // The prologue is a level like the others, although it is the first one in the list.
        for theme in [Theme::Prologue, Theme::Canopy, Theme::Mine, Theme::Canopy, Theme::Keep] {
            go(theme);
            soon("the recordings arrive", || {
                player.fill(&mut block);
                score.ready() && player.shelf().themes.iter().flatten().any(|t| t.0 == theme)
            });
            seen.push(Arc::downgrade(&player.shelf().themes.iter().flatten().find(|t| t.0 == theme).unwrap().1));
        }
        assert_eq!(player.shelf().themes.iter().flatten().count(), 1, "the player lets go of what it does not need");
        soon("old recordings are freed", || seen.iter().filter(|b| b.strong_count() > 0).count() == 1);
        // In a hurry, while the audio device sleeps: nothing piles up, and the last level wins.
        for _ in 0..30 {
            Theme::ALL.iter().for_each(|&t| go(t));
        }
        go(Theme::Lagoon);
        std::thread::sleep(Duration::from_millis(50));
        soon("the last one arrives", || {
            player.fill(&mut block);
            player.shelf().themes.iter().flatten().any(|t| t.0 == Theme::Lagoon)
        });
        assert!(loaded.lock().unwrap().len() < 20, "{:?}", loaded.lock().unwrap());
        drop(score);
        thread.join().unwrap();
    }
}
