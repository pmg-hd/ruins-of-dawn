//! Profile-level progress. The current run and shelf retain their old JSON keys.
//! A stamp survives any number of unfinished trips back to the same place.
use super::{Run, Settings, Ui};
use crate::{
    chapter::Chapter,
    types::*,
    world::level::{self, build::Flag},
};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, sync::LazyLock};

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
    blunderbuss: bool,
}

impl Settings {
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

    /// Carry inventory from the last successful landing. Pickup IDs and deeds are local.
    pub(crate) fn departure(&self, c: Chapter, fresh: bool) -> Option<Run> {
        if !self.passport.unlocked() {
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
            r.loads = last.loads;
        }
        if c == Chapter::Harbour && self.blunderbuss && !r.deeds.contains(&Flag::WharfWon) {
            r.deeds.push(Flag::WharfWon);
        }
        Some(r)
    }
}

/// Stable local pickup IDs already used by Run::taken. Build the three small data
/// manifests once, without a scene, physics, or GPU allocations.
pub(super) fn sun_ids(chapter: Chapter) -> &'static [u32] {
    static SUNS: LazyLock<HashMap<Chapter, Vec<u32>>> = LazyLock::new(|| {
        Chapter::ALL
            .into_iter()
            .map(|c| {
                let level = level::build(c);
                (
                    c,
                    level
                        .items
                        .iter()
                        .enumerate()
                        .filter_map(|(id, i)| (i.kind == Pickup::Secret).then_some(id as u32))
                        .collect(),
                )
            })
            .collect()
    });
    &SUNS[&chapter]
}

pub(super) fn suns(s: &Settings, c: Chapter) -> (u32, u32) {
    let ids = sun_ids(c);
    let total = ids.len() as u32;
    let found = s.run_of(c).map_or(0, |r| {
        let taken = ids.iter().filter(|id| r.taken.contains(id)).count() as u32;
        // Some older profiles have a count but no item list.
        taken.max(r.secrets).min(total)
    });
    (found, total)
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

    /// One snapshot for the checkpoint, the clear, all rewards and the return scene.
    pub(crate) fn return_to_map(&mut self, run: Run, cleared: bool) {
        let c = run.chapter;
        if !self.settings.passport.unlocked() && !(cleared && c == Chapter::Prologue) {
            return;
        }
        let book = &mut self.settings.passport;
        if cleared {
            let entry = book.entries.entry(c).or_default();
            if entry.stamp.is_none() {
                entry.stamp = Some(today());
            }
            entry.finished = true;
            let time = run.stats.seconds;
            if entry.timed && time > 0.0 && entry.best.is_none_or(|best| time < best) {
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
        self.atlas.save_error = self.persistent && !self.settings.save();
    }
}
