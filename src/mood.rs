//! Tells the score what is going on: the state of the game as a `Mood`, its events as `Sting`s.
use crate::{chapter::Chapter, music::{Mood, Sting, Theme}, player::RUN, types::*};

/// What `Reader` needs to know about this frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Facts {
    pub chapter: Chapter,
    pub title: bool,
    pub ending: bool,
    pub menu: bool,
    pub state: MoveState,
    pub speed: f32,
    pub hp: f32,
    /// Metres of air under Kaia.
    pub drop: f32,
    pub indoor: bool,
    /// Somebody is after her.
    pub hunted: bool,
    /// Enemies within `NEAR` metres.
    pub near: usize,
    pub boss: Option<u8>,
}
/// Every level has music of its own.
fn theme(chapter: Chapter) -> Theme {
    match chapter {
        Chapter::Prologue => Theme::Prologue,
        Chapter::Court => Theme::Court,
        Chapter::Harbour => Theme::Harbour,
        Chapter::Necropolis => Theme::Necropolis,
        Chapter::Canopy => Theme::Canopy,
        Chapter::Pass => Theme::Pass,
        Chapter::Roots => Theme::Roots,
        Chapter::Mine => Theme::Mine,
        Chapter::Basalt => Theme::Basalt,
        Chapter::Orrery => Theme::Orrery,
        Chapter::Lagoon => Theme::Lagoon,
        Chapter::Keep => Theme::Keep,
        Chapter::Home => Theme::Home,
    }
}
/// What to play on the way to a level: its own music, which also gives the recordings time to arrive.
pub fn on_the_way(to: Chapter) -> Mood { Mood { theme: theme(to), scene: Music::Explore, ..Mood::default() } }

/// How far an enemy still counts as part of the fight.
pub const NEAR: f32 = 16.0;

/// Seconds that a discovery keeps the music wondering.
const WONDER: f32 = 14.0;
/// Gates often open in pairs.
const DOOR_REST: f32 = 6.0;
/// What opens in a fight or right after it opens because of the fight: no riddle has been solved.
const AFTER_FIGHT: f32 = 4.0;

#[derive(Default)]
pub struct Reader { wonder: f32, door: f32, after: f32, boss: bool, state: MoveState, phase: Option<u8>, hunted: bool, kills: u32 }

impl Reader {
    /// Reads one frame. Answers with the mood and what deserves a musical accent.
    pub fn read(&mut self, dt: f32, f: Facts, events: &[Event]) -> (Mood, Vec<Sting>) {
        let mut out = vec![];
        self.wonder = (self.wonder - dt / WONDER).max(0.0);
        self.door = (self.door - dt).max(0.0);
        self.after = if f.hunted || self.hunted { AFTER_FIGHT } else { (self.after - dt).max(0.0) };
        self.boss = f.boss.is_some() || self.boss && self.hunted;
        for e in events {
            let (sting, wonder) = match e {
                Event::Checkpoint(_) => (Sting::Checkpoint, 0.6),
                Event::Pickup(Pickup::Gem) => (Sting::Gem, 0.0),
                Event::Pickup(Pickup::Secret) => (Sting::Secret, 1.0),
                Event::Sfx(Sfx::DoorOpen, _) if self.door == 0.0 && self.after == 0.0 => { self.door = DOOR_REST; (Sting::PuzzleSolved, 0.8) }
                Event::Sfx(Sfx::Death, _) => (Sting::Death, 0.0),
                // A guardian taken down unseen is no part of any fight. Nobody who falls gets an accent: with every one of them it would sound
                // like a small triumph.
                Event::EnemyDied(_) => { self.kills += (f.hunted || self.hunted) as u32; continue }
                Event::RelicTaken => (Sting::Relic, 1.0),
                _ => continue,
            };
            self.wonder = self.wonder.max(wonder);
            out.push(sting);
        }
        if self.state == MoveState::LedgeSlip && matches!(f.state, MoveState::LedgeHang | MoveState::LedgeShimmy) { out.push(Sting::NarrowEscape) }
        // The first phase is the entrance itself, which the piece already announces.
        if let (Some(old), Some(new)) = (self.phase, f.boss) && new > old { out.push(Sting::BossPhase) }
        // The fanfare belongs to the great guardians alone: after every skirmish it would wear out. The music calms down by itself then.
        // Outrunning everybody is no victory either.
        if self.hunted && !f.hunted {
            let (kills, boss) = (std::mem::take(&mut self.kills), std::mem::take(&mut self.boss));
            if kills > 0 && boss && f.state != MoveState::Dead { out.push(Sting::FightWon) }
        }
        (self.state, self.phase, self.hunted) = (f.state, f.boss, f.hunted);
        (self.mood(&f), out)
    }

    fn mood(&self, f: &Facts) -> Mood {
        let theme = theme(f.chapter);
        let scene = if f.title { Music::Title } else if f.ending { Music::Victory } else if f.boss.is_some() { Music::Boss }
            // With nobody close yet, the music of the place grows tense; the battle begins when one arrives.
            else if f.hunted && f.near > 0 { Music::Combat } else if f.indoor { Music::Temple } else { Music::Explore };
        if f.title || f.ending { return Mood { theme, scene, ..Mood::default() } }
        // One opponent already brings all the drums.
        let crowd = 0.5 + 0.2 * f.near.saturating_sub(1) as f32;
        let danger = if f.boss.is_some() { crowd.max(0.75) } else if f.hunted { crowd } else { 0.0 };
        let hanging = matches!(f.state, MoveState::LedgeHang | MoveState::LedgeShimmy | MoveState::LedgeClimb | MoveState::WallClimb
            | MoveState::PoleSwing | MoveState::GrappleSwing | MoveState::Fall);
        let height = ((f.drop - 3.0) / 14.0).clamp(0.0, 1.0);
        let peril = if f.state == MoveState::LedgeSlip { 1.0 } else if hanging { height } else { 0.0 };
        let motion = if hanging { 0.6 } else { (f.speed / RUN).min(1.0) };
        Mood { theme, scene, danger: danger.min(1.0), peril, wounded: ((0.55 - f.hp) / 0.4).clamp(0.0, 1.0), motion, wonder: self.wonder,
            phase: f.boss.unwrap_or(0), muffled: f.menu }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const STEP: f32 = 1.0 / 60.0;
    fn calm() -> Facts { Facts { hp: 1.0, ..Facts::default() } }

    #[test]
    fn scene_follows_place_and_threat() {
        let mut r = Reader::default();
        let mut scene = |f: Facts| r.read(STEP, f, &[]).0.scene;
        assert_eq!(scene(Facts { title: true, ..calm() }), Music::Title);
        assert_eq!(scene(calm()), Music::Explore);
        assert_eq!(scene(Facts { indoor: true, ..calm() }), Music::Temple);
        assert_eq!(scene(Facts { indoor: true, hunted: true, near: 1, ..calm() }), Music::Combat);
        assert_eq!(scene(Facts { hunted: true, ..calm() }), Music::Explore, "still far away");
        assert_eq!(scene(Facts { hunted: true, boss: Some(0), ..calm() }), Music::Boss);
    }
    #[test]
    fn every_level_has_its_theme() {
        for chapter in Chapter::ALL.into_iter().chain([Chapter::Home]) {
            let code = Chapter::from_code(theme(chapter).name());
            assert_eq!(code, Some(chapter));
            for f in [Facts { title: true, ..calm() }, Facts { ending: true, ..calm() }, calm()] {
                assert_eq!(Reader::default().read(STEP, Facts { chapter, ..f }, &[]).0.theme, theme(chapter));
            }
            assert_eq!(on_the_way(chapter).theme, theme(chapter));
        }
    }
    #[test]
    fn danger_grows_with_the_crowd() {
        let mut r = Reader::default();
        let mut danger = |near| r.read(STEP, Facts { hunted: near > 0, near, ..calm() }, &[]).0.danger;
        let d = [0, 1, 2, 3, 4, 9].map(|n| danger(n));
        assert!(r.read(STEP, Facts { hunted: true, ..calm() }, &[]).0.danger > 0.3, "followed from afar");
        assert!(d[0] == 0.0 && d.is_sorted() && d[1] < d[3] && d[5] == 1.0, "{d:?}");
    }
    #[test]
    fn height_only_scares_while_hanging() {
        let mut r = Reader::default();
        let mut peril = |state, drop| r.read(STEP, Facts { state, drop, ..calm() }, &[]).0.peril;
        assert_eq!(peril(MoveState::Ground, 40.0), 0.0);
        assert_eq!(peril(MoveState::LedgeHang, 2.0), 0.0);
        assert!(peril(MoveState::LedgeHang, 10.0) > 0.4);
        assert_eq!(peril(MoveState::LedgeSlip, 2.0), 1.0);
    }
    #[test]
    fn accents() {
        let mut r = Reader::default();
        let fight = Facts { hunted: true, near: 1, ..calm() };
        assert_eq!(r.read(STEP, fight, &[Event::EnemyDied(1)]).1, []);
        assert_eq!(r.read(STEP, calm(), &[]).1, [], "a skirmish is no triumph");
        let boss = Facts { boss: Some(0), ..fight };
        r.read(STEP, boss, &[]);
        assert_eq!(r.read(STEP, calm(), &[]).1, [], "she only got away");
        r.read(STEP, boss, &[Event::EnemyDied(1)]);
        r.read(STEP, fight, &[]);
        assert_eq!(r.read(STEP, calm(), &[]).1, [Sting::FightWon]);
        assert_eq!(r.read(STEP, calm(), &[Event::EnemyDied(2)]).1, [], "nobody saw it");
        r.read(STEP, fight, &[]);
        assert_eq!(r.read(STEP, calm(), &[]).1, [], "the silent one before does not count");
        let door = [Event::Sfx(Sfx::DoorOpen, Vec3::ZERO)];
        assert_eq!(r.read(STEP, calm(), &door).1, [], "it opens because the fight is over");
        r.read(AFTER_FIGHT, calm(), &[]);
        assert_eq!(r.read(STEP, calm(), &door).1, [Sting::PuzzleSolved]);
        assert_eq!(r.read(STEP, calm(), &door).1, [], "the second leaf of the gate");
        r.read(STEP, Facts { state: MoveState::LedgeSlip, ..calm() }, &[]);
        assert_eq!(r.read(STEP, Facts { state: MoveState::LedgeHang, ..calm() }, &[]).1, [Sting::NarrowEscape]);
        r.read(STEP, Facts { boss: Some(0), ..calm() }, &[]);
        assert_eq!(r.read(STEP, Facts { boss: Some(1), ..calm() }, &[]).1, [Sting::BossPhase]);
    }
    #[test]
    fn wonder_fades() {
        let mut r = Reader::default();
        assert_eq!(r.read(STEP, calm(), &[Event::Pickup(Pickup::Secret)]).0.wonder, 1.0);
        let later = r.read(WONDER * 0.5, calm(), &[]).0.wonder;
        assert!((later - 0.5).abs() < 0.01 && r.read(WONDER, calm(), &[]).0.wonder == 0.0);
    }
}
