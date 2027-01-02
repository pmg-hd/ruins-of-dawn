//! A visit is independent from the run kept in the atlas.

use super::{comforts::Comfort, *};
use crate::{
    ui::home::Panel,
    world::level::home::{self as estate, BOOK, PANEL, WARDROBE, WINDOW, plinth},
};

enum Activity {
    Comfort(Comfort),
    Map,
    View(Panel),
    Wardrobe,
    Door,
    Feed,
    Lap,
    Cancel,
    Lounge(usize),
    Bed,
    Paint,
    Truce,
}
impl Activity {
    fn prompt(&self, back: bool, v: &estate::Visit) -> &'static str {
        match *self {
            Self::Comfort(c) => c.prompt(v),
            Self::Map => "home.table",
            Self::View(Panel::Book) => "home.book",
            Self::View(Panel::Sill(_)) => "home.looksill",
            Self::View(Panel::Case(_)) => "home.case",
            Self::Wardrobe => "home.wardrobe",
            Self::Door if back => "home.catch",
            Self::Door => "home.pull",
            Self::Feed => "home.feed",
            Self::Lap => "home.start",
            Self::Cancel | Self::Truce => "home.stop",
            Self::Lounge(_) => "home.lounge",
            Self::Bed => "home.bed",
            Self::Paint => "home.paint",
        }
    }
}
impl Game {
    fn at_home(&self) -> Option<Activity> {
        let v = &self.world.home;
        let p = self.player.pos;
        if !self.player.on_ground() || self.player.taking_a_seat() {
            return None;
        }
        if p.distance(WARDROBE) < 1.1 {
            return Some(Activity::Wardrobe);
        }
        if let Some(c) = Comfort::near(p) {
            return Some(Activity::Comfort(c));
        }
        if let Some((at, yaw)) = self.world.bed() {
            let q = Quat::from_rotation_y(-yaw) * (p - at);
            if q.y.abs() < 0.46 && (0.9..1.75).contains(&q.x.abs()) && (-0.65..1.05).contains(&q.z) && self.player.bed_in_reach(at, yaw, &self.ph) {
                return Some(Activity::Bed);
            }
        }
        // Everything else waits on the ground.
        if p.y.abs() > 0.46 {
            return None;
        }
        if p.distance(estate::START) < 1.956 {
            return Some(if v.lap.is_some() {
                Activity::Cancel
            } else {
                Activity::Lap
            });
        }
        if p.distance(estate::EASEL) < 1.8 {
            return Some(if v.drill.running() { Activity::Truce } else { Activity::Paint });
        }
        let bed = |k: &usize| p.distance(estate::LOUNGERS[*k].0);
        if let Some(k) = (0..estate::LOUNGERS.len()).min_by(|a, b| bed(a).total_cmp(&bed(b))).filter(|k| bed(k) < 1.95) {
            return Some(Activity::Lounge(k));
        }
        if (3.788..7.821).contains(&p.x) && (7.014..9.219).contains(&p.z) {
            let k = (0..estate::NESTS.len()).min_by(|a, b| {
                p.distance_squared(estate::sill(*a))
                    .total_cmp(&p.distance_squared(estate::sill(*b)))
            })?;
            return Some(Activity::View(Panel::Sill(k)));
        }
        if p.length() < 2.67 {
            return Some(Activity::Map);
        }
        if p.distance(BOOK) < 2.071 {
            return Some(Activity::View(Panel::Book));
        }
        if p.x > 11.42 && p.x < 16.68 && (p.z - WINDOW.z).abs() < 1.27 && v.food <= 0. {
            return Some(Activity::Feed);
        }
        if !v.open && (p.x - PANEL.x).abs() < 2.527 && (p.z - PANEL.z).abs() < 1.459 {
            return Some(Activity::Door);
        }
        if p.x < -8.591 && p.z.abs() > 1.708 && p.z.abs() < 4.231 {
            return (0..Chapter::ALL.len())
                .filter_map(|k| {
                    let d = plinth(k) - p;
                    (d.x.abs() <= 1.086 && d.z.abs() < 2.577).then_some((d.x.abs(), k))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, k)| Activity::View(Panel::Case(k)));
        }
        None
    }

    pub(super) fn at_range(&self) -> bool {
        let p = self.player.pos;
        self.world.chapter() == Chapter::Home
            && (9.84..23.4).contains(&p.x)
            && (-32.49..-15.18).contains(&p.z)
            && p.y < 3.
    }
    pub(super) fn near_bag(&self) -> bool {
        self.world.chapter() == Chapter::Home
            && self.player.chest().distance(self.world.home.bag_at()) < 2.658
    }
    /// The bag as somebody to go for.
    pub(super) fn bag(&self) -> Target {
        Target { id: u32::MAX - 7, pos: self.world.home.bag_at(), radius: 0.41, hp: 1.0, boss: false }
    }
    fn practice(&mut self, ev: &mut Vec<Event>) {
        self.ui.house.score = None;
        self.ui.house.fists = None;
        if self.near_bag() {
            let bag = self.world.home.bag_at();
            if let Some(push) = self.combat.contact(bag, 0.41) {
                let point = bag - push.normalize() * 0.411;
                self.world.home.velocity += push;
                self.ui.punch();
                ev.extend([
                    Event::Sfx(Sfx::MeleeHit, point),
                    Event::Burst(Burst::Impact, point, -push),
                    Event::Rumble(0.221, 0.063),
                ]);
            }
            self.ui.house.fists = Some(self.ui.settings().home.punches);
        }
        if self.at_range() {
            let down = &mut self.world.home.down;
            // Score the painted rings, not their wooden frame or the upright.
            if let Some((k, hit)) = ev.iter().rev().find_map(|e| {
                let Event::Burst(Burst::Impact, p, _) = e else {
                    return None;
                };
                estate::RANGE.iter().enumerate().find_map(|(k, q)| {
                    let d = *p - *q;
                    (down[k] == 0.
                        && (d.z - 0.112).abs() < 0.035
                        && d.x * d.x + d.y * d.y < 0.655 * 0.655)
                        .then_some((k, *p))
                })
            }) {
                down[k] = 4.7;
                ev.push(Event::Sfx(Sfx::Bell, hit));
                ev.push(Event::Burst(Burst::Sparkle, hit, Vec3::Y));
                let n = down.iter().filter(|s| **s > 0.).count() as u8;
                self.ui.range_record(n);
                if n == 5 {
                    self.ui.note_at_home("home.perfect")
                }
            }
            self.ui.house.score = Some(down.iter().filter(|s| **s > 0.).count() as u8);
        }
    }

    pub(super) fn back_to_bell(&mut self) {
        let p = estate::START;
        let yaw = std::f32::consts::PI;
        self.player.respawn(p, yaw);
        self.player.medkits = 0;
        self.combat.reset_actions();
        self.pending = Input::default();
        self.cam.snap(p, yaw);
        self.kaia.reset_physics();
        self.motion = Motion::default();
        self.ui.house = Default::default();
        self.world.home.lap = None;
        self.world.home.gate = 0;
        self.world.home.drill = Default::default();
        self.ui.screen = Screen::Play;
    }

    /// Paint flies at her in the yard. Nothing here hurts.
    fn paint_war(&mut self, ev: &mut Vec<Event>) {
        let drill = &mut self.world.home.drill;
        let house = &mut self.ui.house;
        house.stains.clone_from(&drill.stains);
        let over = drill.update(STEP, &self.player, &self.ph, ev);
        if drill.running() && !estate::Drill::inside(self.player.pos) {
            drill.stop();
            house.paint = None;
            return self.ui.note_at_home("home.stopped");
        }
        if over || drill.running() {
            house.paint = Some((drill.ticks, drill.down, drill.hits));
        } else if house.note.is_none() {
            house.paint = None;
        }
        if over {
            let total = drill.ticks + drill.hits as u32 * estate::FINE;
            house.paint = Some((total, drill.down, drill.hits));
            let clean = drill.hits == 0;
            ev.push(Event::Sfx(Sfx::Checkpoint, self.player.pos));
            self.ui.finish_paint(total, clean);
        }
    }

    /// Settled on a lounger or on her bed, something crosses her mind now and then.
    fn daydream(&mut self, ev: &mut Vec<Event>) {
        let v = &mut self.world.home;
        let rest = self.player.resting();
        v.rest = rest;
        // Dark enough to close one's eyes as well, but her breathing still shows.
        self.ui.house.night = rest.map_or(0., |r| r.asleep * r.asleep * (3. - 2. * r.asleep) * 0.88);
        self.ui.house.abed = rest.is_some_and(|r| r.ready);
        if let Some(r) = rest {
            if r.rested {
                v.hour += 1;
                v.muse = 6.;
                self.ui.slept();
            }
            if r.asleep > 0. {
                v.muse = v.muse.max(5.5)
            }
        }
        if !self.player.at_ease() {
            v.muse = v.muse.max(2.4);
            return;
        }
        self.player.prompt = Some(match rest {
            Some(r) if r.front => "home.ontoback",
            Some(_) => "home.ontofront",
            None => "home.getup",
        });
        v.muse -= STEP;
        if v.muse <= 0. {
            v.muse = if rest.is_some() { 17. } else { 14. };
            ev.push(Event::Say(if rest.is_some() { self.ui.next_bedtime_thought() } else { self.ui.next_thought() }));
        }
    }

    fn circuit(&mut self, ev: &mut Vec<Event>) {
        let v = &mut self.world.home;
        let p = self.player.pos;
        if let Some(ticks) = v.lap {
            if p.x > -19.6 || p.z > 35.2 || p.z < -22.253 {
                v.lap = None;
                v.gate = 0;
                self.ui.house.clock = None;
                self.ui.note_at_home("home.stopped");
                return;
            }
            let elapsed = ticks.saturating_add(1);
            v.lap = Some(elapsed);
            let before = v.gate;
            v.gate = v.guide.passed(before, p);
            if v.gate > before {
                ev.extend([
                    Event::Sfx(Sfx::Bell, p),
                    Event::Burst(Burst::Sparkle, estate::GATES[v.gate - 1].at + Vec3::Y, Vec3::Y),
                ]);
                if v.gate == estate::STAGES {
                    v.lap = None;
                    self.ui.finish_lap(elapsed);
                }
            }
            self.ui.house.clock = Some((elapsed, v.gate));
        } else if self.ui.house.note.is_none() {
            self.ui.house.clock = None;
        }
    }

    pub(super) fn visit_step(&mut self, i: &Input, ev: &mut Vec<Event>) {
        if self.ui.screen != Screen::Play {
            return;
        }
        // Nothing is read over the title card.
        if let Some((s, t)) = self.ui.house.note && self.ui.curtain() == 0. {
            let next = self.ui.house.next.take_if(|_| t <= STEP);
            self.ui.house.note = if t > STEP { Some((s, t - STEP)) } else { next };
        }
        let p = self.player.pos;
        for (k, at) in estate::NESTS.into_iter().enumerate() {
            let d = at - self.player.body();
            if self.world.home.found & (1 << k) == 0
                && d.with_y(0.).length() < 1.079
                && (-0.147..1.565).contains(&d.y)
            {
                self.world.home.found |= 1 << k;
                self.ui.keep_curio(k);
                ev.extend([
                    Event::Sfx(Sfx::Bell, at),
                    Event::Burst(Burst::Sparkle, at, Vec3::Y),
                ]);
            }
        }
        let ball = &mut self.world.home.ball;
        let chest = self.player.chest();
        if ball.advance(STEP, chest, self.player.vel) {
            ev.push(Event::Burst(
                Burst::Splash,
                ball.pos - Vec3::Y * 0.349,
                Vec3::Y,
            ));
        }
        if self.player.state == MoveState::Swim && ball.reach(chest) {
            self.player.prompt = Some("home.tap");
            if i.interact.pressed {
                ball.flick(yaw_dir(self.cam.yaw));
                ev.extend([
                    Event::Burst(Burst::Splash, ball.pos, Vec3::Y),
                    Event::Rumble(0.127, 0.056),
                ]);
                self.player.prompt = None;
            }
        }
        self.circuit(ev);
        let v = &mut self.world.home;
        v.guide.update(STEP, v.lap.map(|_| v.gate), p, ev);
        self.practice(ev);
        self.paint_war(ev);
        self.daydream(ev);
        if let Some(a) = self.at_home() {
            self.player.prompt = Some(a.prompt(p.x > PANEL.x, &self.world.home));
            if i.interact.pressed {
                self.player.prompt = None;
                match a {
                    Activity::Comfort(c) => c.switch(&mut self.world.home, ev),
                    Activity::Lap => {
                        self.world.home.lap = Some(0);
                        self.world.home.gate = 0;
                        self.ui.note_at_home("home.follow");
                        ev.push(Event::Sfx(Sfx::Bell, p));
                    }
                    Activity::Lounge(k) => {
                        let (at, yaw) = estate::LOUNGERS[k];
                        self.world.home.muse = 2.4;
                        self.player.recline(at, yaw, &self.ph);
                    }
                    Activity::Bed => {
                        if let Some((at, yaw)) = self.world.bed() {
                            self.world.home.muse = 3.5;
                            self.player.go_to_bed(at, yaw, &self.ph);
                        }
                    }
                    Activity::Paint => {
                        self.world.home.drill.start();
                        self.ui.note_at_home("home.paintgo");
                        ev.push(Event::Sfx(Sfx::Bell, p));
                    }
                    Activity::Truce => {
                        self.world.home.drill.stop();
                        self.ui.house.paint = None;
                        self.ui.note_at_home("home.stopped")
                    }
                    Activity::Cancel => {
                        self.back_to_bell();
                        self.ui.note_at_home("home.stopped")
                    }
                    Activity::Map => {
                        if self.ui.open_map() {
                            ev.push(Event::Sfx(Sfx::UiAccept, p));
                        } else {
                            self.ui.note_at_home("home.none");
                        }
                    }
                    Activity::View(panel) => {
                        self.ui.visit_panel(panel);
                        ev.push(Event::Sfx(Sfx::UiAccept, p));
                    }
                    Activity::Wardrobe => {
                        self.ui.open_wardrobe();
                        ev.push(Event::Sfx(Sfx::DoorOpen, p));
                    }
                    Activity::Door => {
                        self.world.home.open = true;
                        self.ui.note_at_home("home.spring");
                        ev.push(Event::Sfx(Sfx::DoorOpen, PANEL));
                    }
                    Activity::Feed => {
                        self.world.home.food = 6.42;
                        self.ui.note_at_home("home.fish");
                        ev.push(Event::Sfx(Sfx::Rustle, WINDOW));
                    }
                }
            }
        }
    }

    pub(super) fn home_camera(&self, camera: &mut Camera) -> bool {
        let Some(panel) = self.ui.house.panel else {
            return false;
        };
        let (p, eye, span) = match panel {
            Panel::Sill(k) => {
                let focus = estate::sill(k) + vec3(-0.399, 0.004, 0.);
                (focus, focus + vec3(0., 0.334, -1.467), 0.581)
            }
            Panel::Case(k) => {
                let q = plinth(k);
                let side = q.z.signum();
                let focus = q + vec3(-0.757 * side, 1.512, 0.);
                (focus, focus + vec3(0., 0.227, -side * 2.476), 0.841)
            }
            Panel::Book => {
                let p = BOOK + vec3(0.769, 1.078, 0.);
                (p, p + vec3(0., 1.825, 0.787), 0.718)
            }
        };
        camera.eye = eye;
        camera.target = p;
        camera.fov_y = span;
        true
    }
}

#[cfg(test)]
pub(super) mod tests {
    use crate::{
        chapter::Chapter,
        game::*,
        render::Quality,
        ui::{Run, Settings},
        world::level::{build::Flag, home::TABLE_LANDING},
    };

    pub(crate) fn sample(profile: &str) -> Settings {
        let mut s = Settings {
            session_only: true,
            lang: crate::i18n::current(),
            ..Default::default()
        };
        if profile == "empty" {
            return s;
        }
        let full = profile == "full";
        assert!(full || profile == "mixed");
        s.passport.focus = "02".into();
        s.passport.zoom = 1.47;
        s.passport.pan = vec2(0.11, -0.24);
        s.passport.origin = Chapter::Harbour;
        s.blunderbuss = true;
        for (i, c) in Chapter::ALL.into_iter().enumerate() {
            if !full
                && !matches!(
                    c,
                    Chapter::Prologue
                        | Chapter::Court
                        | Chapter::Harbour
                        | Chapter::Orrery
                        | Chapter::Keep
                )
            {
                continue;
            }
            let run = Run {
                chapter: c,
                layout: u8::from(c == Chapter::Harbour),
                taken: if full {
                    (0..240).collect()
                } else {
                    vec![8, 17, 24]
                },
                secrets: if full {
                    20
                } else {
                    u32::from(c == Chapter::Orrery)
                },
                gems: 63,
                medkits: 3,
                loads: 2,
                deeds: if c == Chapter::Harbour {
                    vec![Flag::WharfWon, Flag::ThirdPage]
                } else {
                    vec![]
                },
                stats: Stats {
                    seconds: 462.25,
                    shots: 45,
                    hits: 39,
                    kills: 12,
                    deaths: 2,
                },
                checkpoint: if c == Chapter::Harbour { 9 } else { 0 },
                ..Default::default()
            };
            if c == Chapter::Harbour {
                s.run = Some(run)
            } else {
                s.shelf.push(run)
            }
            if full || c != Chapter::Harbour && c != Chapter::Orrery {
                s.passport.entries.entry(c).or_default().stamp =
                    Some(format!("2026-12-{:02}", i + 1));
            }
        }
        s
    }

    pub(crate) fn unchanged(before: &Settings, now: &Settings) {
        assert_eq!(before.run, now.run);
        assert_eq!(before.shelf, now.shelf);
        assert_eq!(before.passport, now.passport);
        assert_eq!(before.other_slots, now.other_slots);
        assert_eq!(before.blunderbuss, now.blunderbuss);
    }

    #[test]
    fn a_nap_in_her_own_bed_helps_the_next_expedition() {
        use crate::player::bed;
        let Ok(gpu) = Gpu::new(None, (96, 54)) else {
            return eprintln!("no GPU: skipped");
        };
        let mut renderer = Renderer::new(&gpu, Quality::Low);
        let mut g = Game::new(&gpu, &mut renderer, Chapter::Home);
        let mut audio = Audio::new(None);
        g.ui.adopt(sample("mixed"));
        g.arrive(Trip::Home);
        let (at, yaw) = g.world.bed().expect("a bed");
        let turn = Quat::from_rotation_y(yaw);
        let press = |f: fn(&mut Input) -> &mut Btn| {
            let mut i = Input::default();
            *f(&mut i) = Btn { pressed: true, held: true, released: false };
            i
        };
        // Twice, for now and then an update has no step in it.
        let tap = |g: &mut Game, f: fn(&mut Input) -> &mut Btn| {
            for _ in 0..2 {
                g.update(STEP + 1e-6, &press(f), &mut Audio::new(None));
            }
        };
        // Until the card of the house is gone.
        for _ in 0..360 {
            g.update(STEP + 1e-6, &Input::default(), &mut audio);
        }
        for side in [1.0f32, -1.0] {
            let spot = at + turn * vec3(1.25 * side, 0., 0.5);
            g.player.respawn(spot, 0.);
            let mut wait = |g: &mut Game, seconds: f32, seen: &mut Vec<u8>| {
                for _ in 0..(seconds / STEP) as u32 {
                    g.update(STEP + 1e-6, &Input::default(), &mut audio);
                    if let Some(r) = g.player.resting() && seen.last() != Some(&r.clip) {
                        seen.push(r.clip)
                    }
                }
            };
            let mut seen = vec![];
            wait(&mut g, 0.5, &mut seen);
            assert_eq!(g.player.prompt, Some("home.bed"), "{side}");
            tap(&mut g, |i| &mut i.interact);
            wait(&mut g, 8.5, &mut seen);
            let r = g.player.resting().unwrap_or_else(|| panic!("side {side}: {:?} at {} from {spot}, {:?}", g.player.state, g.player.pos, g.player.prompt));
            assert_eq!((r.side, r.front), (side, false));
            assert_eq!(g.player.prompt, Some("home.ontofront"));
            // For a while she finds something else to do each time.
            wait(&mut g, 60., &mut seen);
            let pastimes: Vec<u8> = seen.iter().copied().filter(|c| (bed::CEILING..=bed::HAIR).contains(c)).collect();
            assert!(pastimes.len() >= 4 && pastimes.windows(4).all(|w| (1..4).all(|k| !w[..k].contains(&w[k]))), "{pastimes:?}");
            tap(&mut g, |i| &mut i.interact);
            wait(&mut g, 40., &mut seen);
            assert!(g.player.resting().is_some_and(|r| r.front));
            assert!(seen.iter().any(|c| (bed::KICK..=bed::CHEEK).contains(c)), "{seen:?}");
            assert_eq!(g.player.prompt, Some("home.ontoback"));
            // Asleep: she turns over, curls up, it gets dark, and she wakes by herself.
            g.player.hp = 0.4;
            let hour = g.world.home.hour;
            tap(&mut g, |i| &mut i.crouch);
            seen.clear();
            let mut night = 0f32;
            for _ in 0..46 {
                wait(&mut g, 0.5, &mut seen);
                night = night.max(g.ui.house.night);
            }
            assert!(seen.windows(4).any(|w| w == [bed::ROUND, bed::BACK, bed::CURL, bed::SLEEP]) || seen.windows(3).any(|w| w == [bed::ROUND, bed::CURL, bed::SLEEP]), "{seen:?}");
            assert!(seen.contains(&bed::WAKE) && night > 0.8 && g.ui.house.night < 0.01, "{seen:?} {night}");
            assert_eq!((g.player.hp, g.world.home.hour), (1.0, hour + 1));
            assert!(g.ui.settings().home.rested);
            // Any step gets her up, on the side she came from.
            let mut walk = Input::default();
            walk.mv = Vec2::Y;
            for _ in 0..20 {
                g.update(STEP + 1e-6, &walk, &mut Audio::new(None));
            }
            wait(&mut g, 4., &mut seen);
            assert_eq!(g.player.state, MoveState::Ground);
            assert!(((turn.inverse() * (g.player.pos - at)).x - side * 1.2).abs() < 0.35);
        }
        let mut save = Settings { session_only: true, ..Default::default() };
        save.home = serde_json::from_str(&serde_json::to_string(&g.ui.settings().home).unwrap()).unwrap();
        assert!(save.home.rested);
        assert!(g.ui.spend_rest() && !g.ui.spend_rest());
    }

    #[test]
    fn an_afternoon_at_home_preserves_a_journey() {
        let Ok(gpu) = Gpu::new(None, (96, 54)) else {
            return eprintln!("no GPU: skipped");
        };
        let mut renderer = Renderer::new(&gpu, Quality::Low);
        let mut g = Game::new(&gpu, &mut renderer, Chapter::Home);
        let mut audio = Audio::new(None);
        for profile in ["empty", "mixed", "full"] {
            let before = sample(profile);
            assert!(before.departure(Chapter::Home, true).is_none());
            g.ui.adopt(before.clone());
            g.arrive(Trip::Home);
            assert_eq!(g.ui.screen, Screen::Play);
            assert_eq!(g.player.pos, TABLE_LANDING);
            let mut commands = vec![];
            g.dispatch(vec![Event::Progress(0)], &mut audio, &mut commands);
            assert_eq!(
                g.world.home.display,
                match profile {
                    "empty" => 0,
                    "mixed" => 0b100000000111,
                    _ => 0xfff,
                }
            );
            g.ui.keep_curio(1);
            g.ui.finish_lap(1101);
            g.ui.finish_lap(1303);
            g.ui.range_record(4);
            g.ui.range_record(2);
            // Reset while running returns to the bell. A second reset returns
            // to the table, even for a visit started with an occupied slot.
            g.world.home.lap = Some(211);
            g.world.home.gate = 3;
            g.ui_action(UiAction::RestartCheckpoint, &mut audio, &mut commands);
            assert_eq!(g.player.pos, crate::world::level::home::START);
            assert!(g.world.home.lap.is_none());
            assert_eq!(g.world.home.gate, 0);
            g.ui_action(UiAction::RestartCheckpoint, &mut audio, &mut commands);
            assert_eq!(g.player.pos, TABLE_LANDING);
            g.player.respawn(vec3(2., -3.633, 21.4), 0.);
            for _ in 0..36 {
                g.update(STEP + 1e-6, &Input::default(), &mut audio);
            }
            assert_eq!(g.player.state, MoveState::Swim);
            g.leave(Some(4200));
            // A save from before the clear has no house to come back to.
            let open = before.passport.unlocked();
            assert_eq!(g.ui.settings().recent_home(4201), open);
            assert_eq!(g.ui.settings().first_chapter(4201) == Chapter::Home, open);
            assert!(!g.ui.settings().recent_home(7801));
            g.reopen(4204);
            if !open {
                assert_eq!(g.ui.screen, Screen::Pause);
                g.new_game();
            }
            assert_eq!(g.player.pos, TABLE_LANDING);
            assert_eq!(g.ui.screen, Screen::Pause);
            assert_ne!(g.player.state, MoveState::Swim);
            assert_eq!(g.ui.settings().home.flight_ticks, Some(1101));
            assert_eq!(g.ui.settings().home.targets, 4);
            assert_eq!(g.world.home.found, 2);
            g.ui_action(UiAction::QuitToTitle, &mut audio, &mut commands);
            assert_eq!(g.ui.screen, Screen::Title);
            assert_eq!(g.stats().seconds, 0.);
            assert!(!g.ui.settings().recent_home(4206));
            if before.run.is_some() {
                g.ui_action(UiAction::Continue, &mut audio, &mut commands);
                assert!(matches!(
                    commands.as_slice(),
                    [Request::Travel(Chapter::Harbour)]
                ));
                assert_eq!(g.trip.take(), Some(Trip::Continue));
            }
            unchanged(&before, g.ui.settings());
        }
    }

    fn press(pick: impl Fn(&mut Input) -> &mut Btn) -> Input {
        let mut i = Input::default();
        *pick(&mut i) = Btn { held: true, pressed: true, released: false };
        i
    }

    #[test]
    fn every_journey_starts_and_ends_at_home() {
        let Ok(gpu) = Gpu::new(None, (96, 54)) else {
            return eprintln!("no GPU: skipped");
        };
        let mut r = Renderer::new(&gpu, Quality::Low);
        let (mut audio, mut req) = (Audio::new(None), vec![]);
        let mut level = Game::new(&gpu, &mut r, Chapter::Prologue);
        // Keep the wardrobe and travel saves in the test session, including
        // after the house adopts this profile and hands it back to the level.
        level.ui.adopt(sample("empty"));
        level.arrive(Trip::NewGame);
        level.ui_action(UiAction::Home, &mut audio, &mut req);
        assert!(req.is_empty() && level.trip.is_none(), "the prologue comes first");
        level.stats.seconds = 70.;
        level.dispatch(vec![Event::RelicTaken], &mut audio, &mut req);
        assert_eq!(level.ui.screen, Screen::Levels);
        level.update(STEP, &Input::default(), &mut audio);
        assert_eq!(level.update(STEP, &press(|i| &mut i.confirm), &mut audio), [Request::Travel(Chapter::Home)]);
        let trip = level.trip.take().expect("the way home");
        assert_eq!(trip, Trip::Home);

        let mut g = Game::new(&gpu, &mut r, Chapter::Home);
        g.ui.adopt(level.ui.settings().clone());
        assert_eq!(g.ui.settings().first_chapter(0), Chapter::Home);
        g.arrive(trip);
        assert_eq!((g.ui.screen, g.player.pos), (Screen::Play, TABLE_LANDING));
        assert_eq!(g.world.home.display, 1, "the Heart is in the gallery");
        assert_eq!(g.ui.house.note.unwrap().0, "home.welcome");
        let mut told = vec![];
        for _ in 0..(18. / STEP) as u32 {
            g.update(STEP + 1e-6, &Input::default(), &mut audio);
            if let Some((s, _)) = g.ui.house.note && told.last() != Some(&s) {
                told.push(s);
            }
        }
        assert_eq!(told, ["home.welcome", "home.newpiece"]);

        // The clothes hang within a few steps of the table.
        g.player.respawn(crate::world::level::home::WARDROBE, -std::f32::consts::FRAC_PI_2);
        for _ in 0..30 {
            g.update(STEP + 1e-6, &Input::default(), &mut audio);
        }
        assert_eq!(g.player.prompt, Some("home.wardrobe"));
        for _ in 0..3 {
            g.update(STEP + 1e-6, &press(|i| &mut i.interact), &mut audio);
        }
        assert_eq!(g.ui.screen, Screen::Wardrobe);
        g.update(STEP, &press(|i| &mut i.back), &mut audio);
        assert_eq!(g.ui.screen, Screen::Play);

        // One press at the table and the map is open. Closing it leaves her there.
        g.player.respawn(vec3(0., 0., -2.036), 0.);
        for _ in 0..30 {
            g.update(STEP + 1e-6, &Input::default(), &mut audio);
        }
        assert_eq!(g.player.prompt, Some("home.table"));
        g.update(STEP + 1e-6, &press(|i| &mut i.interact), &mut audio);
        assert_eq!((g.ui.screen, g.ui.settings().passport.focus.as_str()), (Screen::Levels, "00"));
        g.update(STEP, &press(|i| &mut i.back), &mut audio);
        assert_eq!(g.ui.screen, Screen::Play);
        // So does the key of the map, from anywhere.
        for _ in 0..2 {
            g.update(STEP, &press(|i| &mut i.map), &mut audio);
            assert_eq!(g.ui.screen, Screen::Levels);
            g.update(STEP, &press(|i| &mut i.map), &mut audio);
            assert_eq!(g.ui.screen, Screen::Play);
        }

        // A short absence at the map does not outlive the next departure.
        assert!(g.ui.open_map());
        g.leave(Some(4200));
        assert!(g.ui.settings().recent_home(4201));
        level.ui.adopt(g.ui.settings().clone());
        level.arrive(Trip::Expedition { run: Box::new(level.ui.settings().departure(Chapter::Prologue, true).unwrap()), fresh: true });
        // Looking at the map in the middle of an expedition is part of it: nothing is lost if the game ends there.
        level.ui.screen = Screen::Pause;
        level.update(STEP, &press(|i| &mut i.map), &mut audio);
        assert!(level.ui.screen == Screen::Levels && level.ui.in_game());
        level.stats.seconds = 12.;
        level.checkpoint = 1;
        level.leave(Some(4250));
        let kept = level.ui.saved_run().unwrap().clone();
        assert_eq!((kept.checkpoint, kept.stats.seconds, kept.left), (1, 12., Some(4250)));
        assert!(!level.ui.settings().passport.on_map);
        // From there she goes straight on to another region, with this one put away.
        req.clear();
        level.ui_action(UiAction::Leave { chapter: Chapter::Court, fresh: true }, &mut audio, &mut req);
        assert_eq!(req, [Request::Travel(Chapter::Court)]);
        assert!(matches!(level.trip.take(), Some(Trip::Expedition { run, fresh: true }) if run.chapter == Chapter::Court && run.checkpoint == 0));
        let s = level.ui.settings().clone();
        assert!(s.passport.on_map && s.passport.focus == "court" && s.departure(Chapter::Prologue, false).unwrap().checkpoint == 1);
        level.arrive(Trip::Expedition { run: Box::new(s.departure(Chapter::Prologue, true).unwrap()), fresh: true });
        level.leave(Some(4300));
        assert!(!level.ui.settings().recent_home(4301));
        assert_eq!(level.ui.settings().first_chapter(4301), Chapter::Prologue);
        // A cold start between expeditions waits at the title, in front of the furnished house.
        g.ui.mark_home(None);
        g.world.home.display = 0;
        g.ui.screen = Screen::Title;
        g.reopen(9000);
        assert_eq!((g.ui.screen, g.world.home.display), (Screen::Title, 1));

        // Both are told only once.
        g.arrive(Trip::Home);
        assert!(g.ui.house.note.is_none());
        assert!(g.ui.open_map());
        assert_eq!(g.ui.screen, Screen::Levels);
        req.clear();
        g.ui_action(UiAction::Play { chapter: Chapter::Prologue, fresh: true }, &mut audio, &mut req);
        assert_eq!(req, [Request::Travel(Chapter::Prologue)]);
    }
}
