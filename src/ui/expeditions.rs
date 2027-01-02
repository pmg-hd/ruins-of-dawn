//! Profile-level progress. The current run and shelf retain their old JSON keys.
//! A stamp survives any number of unfinished trips back to the same place.
use super::{Run, Settings, Ui};
use crate::{
    chapter::Chapter,
    types::*,
    world::level::build::Flag,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Entry {
    /// An empty date is a clear imported from a version without a calendar.
    pub stamp: Option<String>,
    pub best: Option<f32>,
    pub finished: bool,
    pub timed: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Passport {
    pub entries: HashMap<Chapter, Entry>,
    pub on_map: bool,
    pub origin: Chapter,
    pub focus: String,
    pub zoom: f32,
    pub pan: Vec2,
    pub collapsed: bool,
    pub slot: usize,
}
impl Default for Passport {
    fn default() -> Self {
        Self {
            entries: HashMap::new(),
            on_map: false,
            origin: Chapter::Prologue,
            focus: "00".into(),
            zoom: 1.0,
            pan: Vec2::ZERO,
            collapsed: false,
            slot: 1,
        }
    }
}
impl Passport {
    pub fn validate(&mut self) {
        self.zoom = self.zoom.clamp(1.0, 2.5);
        self.pan = self.pan.clamp(Vec2::splat(-1.0), Vec2::ONE);
        self.on_map &= self.unlocked();
    }
    pub fn cleared(&self, c: Chapter) -> bool {
        self.entries.get(&c).is_some_and(|e| e.stamp.is_some())
    }
    pub fn unlocked(&self) -> bool {
        self.cleared(Chapter::Prologue)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Slot {
    run: Option<Run>,
    shelf: Vec<Run>,
    passport: Passport,
    home: super::home::Album,
    blunderbuss: bool,
}

impl Settings {
    /// The shipped manifest was kept in order (including all consumables).
    /// Version zero has an unordered tower, store and garden. None of these
    /// alone proves a gondola ride or a clock solution.
    pub(super) fn migrate_marenza(&mut self) {
        use Flag::*;
        let upgrade = |r: &mut Run, book: &Passport, armed: &mut bool| {
            if r.chapter != Chapter::Harbour {
                return;
            }
            let cleared = book.cleared(Chapter::Harbour);
            // Only the new layout can prove the physical drop was pending.
            // Legacy or already-armed runs own their exact remaining loads.
            if r.layout == 1 && r.deeds.contains(&WharfWon) && !r.deeds.contains(&ShipReady) && !*armed && r.loads == 0 {
                r.loads = crate::types::Arsenal::FIRST;
            }
            if r.layout == 0 {
                // A cleared passport proves the page was picked up, even on
                // an old revisit where the transient relic flag was dropped.
                let won = r.deeds.contains(&WharfWon) || cleared;
                let open = won || r.deeds.contains(&ArsenalOpen) || [StoreChain, TowerChain, GardenChain].iter().all(|f| r.deeds.contains(f));
                let old = r.checkpoint;
                r.checkpoint = match old {
                    0 => 0,
                    1 => 1,
                    2 | 4 | 5 => 2,
                    3 => 3,
                    6 => 6,
                    7 if open => 7,
                    8 | 9 if won => 9,
                    8 | 9 if open => 8,
                    _ => {
                        eprintln!("unresolved Marenza checkpoint {old}, retaining pre-bells backup");
                        2
                    }
                };
                if open {
                    r.deeds.extend([BoatDocked, TowerChain, StoreChain, ClockStopped, PinTaken, ArsenalOpen]);
                }
                if won {
                    r.deeds.push(WharfWon);
                }
                if cleared {
                    r.deeds.push(ThirdPage);
                }
                if r.taken.iter().any(|id| *id >= 48) {
                    eprintln!("unknown Marenza item, retaining original IDs and pre-bells backup");
                }
                r.layout = 1;
            }
            if r.deeds.contains(&WharfWon) {
                *armed = true;
                r.deeds.push(ShipReady);
            }
            r.deeds.sort_unstable();
            r.deeds.dedup();
            let found = [8, 18, 33].iter().filter(|id| r.taken.contains(id)).count() as u32;
            r.secrets = r.secrets.max(found).min(3);
        };
        for r in self.run.iter_mut().chain(&mut self.shelf) {
            upgrade(r, &self.passport, &mut self.blunderbuss);
        }
        for s in &mut self.other_slots {
            for r in s.run.iter_mut().chain(&mut s.shelf) {
                upgrade(r, &s.passport, &mut s.blunderbuss);
            }
        }
    }

    pub(super) fn has_relic(&self, c: Chapter) -> bool {
        self.passport.cleared(c)
            || c == Chapter::Canopy && self.run_of(c).is_some_and(|r| r.deeds.contains(&Flag::BronzeSeed))
            || c == Chapter::Pass && self.run_of(c).is_some_and(|r| r.deeds.contains(&Flag::EngravedChime))
            || c == Chapter::Roots && self.run_of(c).is_some_and(|r| r.deeds.contains(&Flag::CitySeal))
            || c == Chapter::Mine && self.run_of(c).is_some_and(|r| r.deeds.contains(&Flag::CopperStamp))
            || c == Chapter::Keep && self.run_of(c).is_some_and(|r| r.deeds.contains(&Flag::IvoryRook))
            || c == Chapter::Lagoon && self.run_of(c).is_some_and(|r| r.deeds.contains(&Flag::Compass))
            || c == Chapter::Orrery && self.run_of(c).is_some_and(|r| r.deeds.contains(&Flag::Astrolabe))
            || c == Chapter::Basalt && self.run_of(c).is_some_and(|r| r.deeds.contains(&Flag::BlackLens))
            || c == Chapter::Necropolis && self.run_of(c).is_some_and(|r| r.deeds.contains(&Flag::Oar))
            || c == Chapter::Harbour && self.run_of(c).is_some_and(|r| r.deeds.contains(&Flag::ThirdPage))
    }

    /// Old builds only wrote a later chapter after taking the previous relic.
    /// Even the final Aethra checkpoint alone says nothing about that interaction.
    pub(super) fn legacy_passport(&self) -> Passport {
        let mut book = Passport::default();
        let mut mark = |c| {
            let e = book.entries.entry(c).or_default();
            e.stamp = Some(String::new());
            e.finished = self.run_of(c).is_none_or(|r| !r.begun());
        };
        let harbour = self.run_of(Chapter::Harbour).is_some() || self.blunderbuss;
        if harbour || self.run_of(Chapter::Court).is_some() {
            mark(Chapter::Prologue);
        }
        if harbour {
            mark(Chapter::Court);
        }
        if let Some(r) = &self.run {
            book.origin = r.chapter;
            book.focus = super::atlas::destination(r.chapter).id.into();
        }
        book
    }

    fn take_slot(&mut self) -> Slot {
        Slot {
            run: self.run.take(),
            shelf: std::mem::take(&mut self.shelf),
            passport: std::mem::take(&mut self.passport),
            home: std::mem::take(&mut self.home),
            blunderbuss: std::mem::take(&mut self.blunderbuss),
        }
    }

    pub(super) fn next_slot(&mut self) {
        if self.other_slots.is_empty() {
            return;
        }
        let current = self.take_slot();
        self.other_slots.push(current);
        let next = self.other_slots.remove(0);
        (self.run, self.shelf, self.passport, self.blunderbuss) =
            (next.run, next.shelf, next.passport, next.blunderbuss);
        self.home = next.home;
        self.passport.validate();
    }

    pub(super) fn new_slot(&mut self) {
        if self.run.is_some() || !self.shelf.is_empty() || self.passport.unlocked() {
            let old = self.take_slot();
            self.other_slots.push(old);
            self.passport.slot = self.other_slots.len() + 1;
        }
    }

    pub(super) fn resumable(&self, c: Chapter) -> bool {
        self.run_of(c).is_some_and(|r| self.passport.entries.get(&c).map_or(r.begun(), |e| !e.finished))
    }

    /// Whether there is anything to undo in a place: an unfinished run or a clear.
    pub(super) fn replayable(&self, c: Chapter) -> bool {
        c != Chapter::Home && (self.resumable(c) || self.passport.cleared(c))
    }

    /// Forgets what happened in a place, so that its next visit begins like the first one: mechanisms, enemies, waystones and supplies.
    /// The suns, the stamp, the best time and every other expedition stay.
    pub(super) fn start_over(&mut self, c: Chapter) {
        let Some(run) = self.run.iter_mut().chain(&mut self.shelf).find(|r| r.chapter == c) else { return };
        let suns = sun_ids(c);
        let old = std::mem::take(run);
        *run = Run {
            chapter: c,
            layout: old.layout,
            taken: old.taken.into_iter().filter(|id| suns.contains(id)).collect(),
            secrets: old.secrets,
            gems: old.gems,
            medkits: old.medkits,
            loads: old.loads,
            anew: true,
            ..Default::default()
        };
    }

    /// Carry inventory from the last successful landing. Pickup IDs and deeds are local.
    pub(crate) fn departure(&self, c: Chapter, fresh: bool) -> Option<Run> {
        if c == Chapter::Home || !self.passport.unlocked() {
            return None;
        }
        let mut r = self.run_of(c).cloned().unwrap_or(Run { chapter: c, ..Default::default() });
        if !fresh && !self.resumable(c) {
            return None;
        }
        if fresh {
            r.checkpoint = 0;
            r.stats = Default::default();
        }
        r.left = None;
        if let Some(last) = &self.run {
            // Old shelves can contain a higher total than the active chapter.
            r.gems = last.gems.max(r.gems);
            r.medkits = last.medkits;
            if self.run_of(c).is_none() {
                r.loads = last.loads;
            }
        }
        if c == Chapter::Harbour {
            r.layout = 1;
            // Each slot has one persistent expedition per chapter. A fresh
            // revisit restarts the clock, not the collection or its inhabitants.
            r.pocket.get_or_insert_with(|| crate::enemies::Pocket::shed(self.passport.slot, r.layout as u32));
        }
        if c == Chapter::Necropolis {
            r.pocket.get_or_insert_with(|| crate::enemies::Pocket::dunes(self.passport.slot));
        }
        Some(r)
    }
}

/// Local indices in Run::taken, also used for the sockets in the gallery.
/// A visit should never have to build the twelve campaign maps. The regression
/// test below checks the pickup order in the actual maps.
pub(crate) const fn sun_ids(chapter: Chapter) -> &'static [u32] {
    use Chapter::*;
    match chapter {
        Prologue => &[5, 22, 41, 63, 69],
        Court => &[19, 24, 26, 45, 46],
        Harbour => &[8, 18, 33],
        Necropolis => &[6, 20],
        Canopy | Roots | Mine | Keep => &[0, 1],
        Orrery => &[0, 1, 6, 8],
        Pass => &[2, 3],
        Basalt => &[1, 2],
        Lagoon => &[1, 3],
        Home => &[],
    }
}

#[test]
fn gallery_tracks_every_actual_sun_id() {
    for c in Chapter::ALL {
        let level = crate::world::level::build(c);
        let ids: Vec<_> = level.items.iter().enumerate()
            .filter_map(|(id, i)| (i.kind == Pickup::Secret).then_some(id as u32))
            .collect();
        assert_eq!(sun_ids(c), ids, "{c:?}");
        assert!(ids.len() <= u16::BITS as usize);
    }
}

impl Settings {
    /// Use the same sockets in the atlas count, the relief and its close-up.
    /// Earlier saves sometimes kept a count without all of the individual IDs.
    pub(super) fn sun_mask(&self, c: Chapter) -> u16 {
        let Some(run) = self.run_of(c) else { return 0 };
        let ids = sun_ids(c);
        let mut marks = 0u16;
        for (n, id) in ids.iter().enumerate() {
            if run.taken.contains(id) {
                marks |= 1 << n;
            }
        }
        for n in 0..ids.len() {
            if marks.count_ones() >= run.secrets {
                break;
            }
            marks |= 1 << n;
        }
        marks
    }
}

pub(super) fn suns(s: &Settings, c: Chapter) -> (u32, u32) {
    (s.sun_mask(c).count_ones(), sun_ids(c).len() as u32)
}

fn today() -> String {
    use sdl3::sys::time::{SDL_GetCurrentTime, SDL_TimeToDateTime};
    let (mut ticks, mut date) = (Default::default(), Default::default());
    // Both output pointers refer to live locals. A clock failure must not cost a stamp.
    if unsafe { SDL_GetCurrentTime(&mut ticks) && SDL_TimeToDateTime(ticks, &mut date, true) } {
        format!("{:04}-{:02}-{:02}", date.year, date.month, date.day)
    } else {
        String::new()
    }
}

impl Ui {
    pub(crate) fn new_slot(&mut self) {
        self.settings.new_slot();
    }

    pub(crate) fn land(&mut self, run: Run, fresh: bool) {
        let book = &mut self.settings.passport;
        book.on_map = false;
        book.origin = run.chapter;
        book.focus = super::atlas::destination(run.chapter).id.into();
        let entry = book.entries.entry(run.chapter).or_default();
        entry.finished = false;
        if fresh {
            // Cleared shortcuts can give a collector a much shorter route.
            entry.timed = run.checkpoint == 0 && run.deeds.is_empty();
        }
        self.settings.put_run(run);
        self.save();
    }

    /// From the pause menu: `run` is where she is now, with the suns that she has just found.
    pub(crate) fn start_over(&mut self, run: Run) {
        let chapter = run.chapter;
        self.settings.put_run(run);
        self.settings.start_over(chapter);
        self.stats = None;
        self.save();
    }

    /// One snapshot for the checkpoint, the clear, all rewards and the return scene.
    /// `false` while it is not safely stored.
    pub(crate) fn return_to_map(&mut self, mut run: Run, cleared: bool) -> bool {
        run.anew &= !cleared;
        let c = run.chapter;
        if !self.settings.passport.unlocked() && !(cleared && c == Chapter::Prologue) {
            return false;
        }
        let book = &mut self.settings.passport;
        let mut record = false;
        let result = (run.stats, run.secrets, run.gems);
        if cleared {
            let entry = book.entries.entry(c).or_default();
            if entry.stamp.is_none() {
                entry.stamp = Some(today());
            }
            entry.finished = true;
            let time = run.stats.seconds;
            if entry.timed && time > 0.0 && entry.best.is_none_or(|best| time < best) {
                record = entry.best.is_some();
                entry.best = Some(time);
            }
            entry.timed = false;
        }
        book.origin = c;
        book.focus = super::atlas::destination(c).id.into();
        book.pan = Vec2::ZERO;
        book.zoom = 1.0;
        book.on_map = true;
        self.settings.put_run(run);
        self.show_map();
        if cleared && result.0.seconds > 0. {
            self.atlas.finish = Some(super::atlas::Finish { stats: result.0, secrets: result.1, gems: result.2, record });
        }
        self.atlas.save_error = self.persistent && !self.settings.save();
        !self.atlas.save_error
    }
}
