//! Ties the systems together: fixed 60 Hz step, event dispatch and `Frame` assembly.
//!
//! The screen has its own beat. A step runs as soon as its time begins, and each frame shows the moment it stands for between the last
//! two steps (`Motion`): movement stays even at every frame rate and in slow motion.
use crate::{anim::Animator, audio::{Audio, Surroundings}, camera::CameraRig, chapter::Chapter, character::Kaia, combat::Combat, dualsense::Feel, enemies::Enemies, gpu::Gpu, input::TouchView, mood::{Facts, NEAR, Reader},
    player::{Player, comfort::Kit}, render::Renderer, types::*, ui::{Hud, Run, Screen, TouchLayout, Ui, UiAction, Video, touch::{Layout, Situation}}, voice::{Line, Voice}, world::{World, physics::Physics}};
use std::collections::HashMap;

mod comforts;
mod home;
mod torch;
#[cfg(test)]
mod stairs;
#[cfg(test)]
mod hunter;
#[cfg(test)]
mod ring;
#[cfg(test)]
mod loose;
#[cfg(test)]
mod voyage;

pub const STEP: f32 = 1.0 / 60.0;
/// Frames that last hardly longer than a step, in seconds, do not make the next one start.
const SLACK: f32 = 1e-4;

/// Changes the platform layer has to apply.
#[derive(Clone, Copy, Debug, PartialEq)] pub enum Request { Exit, /// Loads another chapter and then hands it `Game::trip`.
    Travel(Chapter), Video(Video), Rumble(f32, f32) }

/// Why another chapter is loaded.
#[derive(Clone, Debug, PartialEq)] pub enum Trip { NewGame, Home, Expedition { run: Box<Run>, fresh: bool }, Continue }

pub struct Game {
    pub trip: Option<Trip>,
    studio: Option<crate::character::Studio>,
    pub world: World, pub ph: Physics, pub player: Player, pub cam: CameraRig, pub enemies: Enemies, pub combat: Combat, pub kaia: Kaia,
    pub anim: Animator, pub ui: Ui, pub checkpoint: u32, pub particles: crate::particles::Particles,
    time: f32, /// How far the picture is ahead of the simulation; mostly negative.
    acc: f32, motion: Motion, slowmo: f32, /// Real seconds that the time all but stands still.
    hitstop: f32, hurt: f32, fade: f32, dead_t: f32, mood: Reader, voice: Voice, voice_gain: f32, stats: Stats, /// Input that waits for the next fixed step: above 60 Hz many frames run none.
    pending: Input,
    /// Where she last rustled through high grass.
    grass: Option<Vec3>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)] #[serde(default)] pub struct Stats { pub shots: u32, pub hits: u32, pub kills: u32, pub deaths: u32, pub seconds: f32 }

/// How far everything went in the last step.
#[derive(Default)]
struct Motion {
    /// Present place, and what leads back to the one before.
    draws: HashMap<MeshId, Vec<(Mat4, Mat4)>>,
    /// The same with the direction of streaks.
    sprites: HashMap<Sprite, Vec<([Vec3; 2], [Vec3; 2])>>,
    skinned: Vec<SkinnedDraw>,
    /// Position, tilt and lift of Kaia one step ago.
    player: Option<(Vec3, Quat, f32)>,
    targets: Vec<Target>,
}
impl Motion {
    /// Both frames come from the same camera, which makes them list the same things in the same order.
    fn between(old: Frame, new: &Frame) -> Self {
        /// Metres per step: whatever goes farther was put there.
        const LEAP: f32 = 1.0;
        let mut m = Self::default();
        let same = |a: &Draw, b: &Draw| a.mesh == b.mesh && a.xf.w_axis.distance_squared(b.xf.w_axis) < LEAP * LEAP;
        pairs(&old.draws, &new.draws, same, |a, b| {
            if a.xf != b.xf { m.draws.entry(b.mesh).or_default().push((b.xf, a.xf - b.xf)) }
        });
        let same = |a: &Particle, b: &Particle| (a.sprite, a.additive) == (b.sprite, b.additive) && a.pos.distance_squared(b.pos) < LEAP * LEAP * 0.25;
        pairs(&old.particles, &new.particles, same, |a, b| {
            if a.pos != b.pos { m.sprites.entry(b.sprite).or_default().push(([b.pos, b.stretch], [a.pos - b.pos, a.stretch - b.stretch])) }
        });
        m.skinned = old.skinned;
        m
    }
    /// Takes the picture back by a part of a step, 0..1.
    fn rewind(&self, late: f32, f: &mut Frame) {
        if late <= 0.0 { return }
        for d in &mut f.draws {
            let Some(all) = self.draws.get(&d.mesh) else { continue };
            // What turns to the camera is not quite where it was seen before.
            let near = |(at, _): &&(Mat4, Mat4)| at.w_axis.distance_squared(d.xf.w_axis) < 0.01;
            if let Some((_, back)) = all.iter().find(|(at, _)| *at == d.xf).or_else(|| all.iter().find(near)) { d.xf += *back * late }
        }
        for p in &mut f.particles {
            let Some(all) = self.sprites.get(&p.sprite) else { continue };
            if let Some((_, back)) = all.iter().find(|(at, _)| at[0].distance_squared(p.pos) < 1e-6) { p.pos += back[0] * late; p.stretch += back[1] * late }
        }
        for (d, old) in f.skinned.iter_mut().zip(&self.skinned).filter(|(d, old)| d.mesh == old.mesh) {
            let leap = d.palette.first().zip(old.palette.first()).is_none_or(|(a, b)| a.w_axis.distance(b.w_axis) > 1.0);
            if leap { continue }
            for (a, b) in d.palette.iter_mut().zip(&old.palette) { *a += (*b - *a) * late }
            for (a, b) in d.morphs.iter_mut().zip(&old.morphs) { *a += (*b - *a) * late }
            if let Some(rows) = d.wet.as_mut() {
                let previous = old.wet.as_deref().unwrap_or(&[[0.0; 4]; WET_BANDS]);
                for (a, b) in rows.iter_mut().flatten().zip(previous.iter().flatten()) { *a += (*b - *a) * late }
            }
            d.head_fwd = d.head_fwd.lerp(old.head_fwd, late).normalize_or(d.head_fwd);
        }
    }
}
/// Calls `f` with everything in `new` and the same thing in `old`. Some may have gone or come.
fn pairs<T>(old: &[T], new: &[T], same: impl Fn(&T, &T) -> bool, mut f: impl FnMut(&T, &T)) {
    if old.len() == new.len() { return old.iter().zip(new).filter(|(a, b)| same(a, b)).for_each(|(a, b)| f(a, b)) }
    /// Pieces of the largest creature.
    const GONE: usize = 64;
    let mut rest = old;
    for b in new {
        let Some(k) = rest.iter().take(GONE).position(|a| same(a, b)) else { continue };
        f(&rest[k], b);
        rest = &rest[k + 1..];
    }
}

impl Game {
    /// The guardian on the bar. The one in the fig moves like the Colossus and has a name of its own.
    fn giant(&self) -> Option<(&'static str, f32, u8)> {
        let canopy = self.world.chapter() == Chapter::Canopy;
        self.enemies.boss().map(|b| if canopy && b.0 == "enemy.colossus" { ("enemy.mantis", b.1, b.2) } else { b })
    }
    pub fn new(gpu: &Gpu, r: &mut Renderer, chapter: Chapter) -> Self {
        Self::with_level(gpu, r, crate::world::level::build(chapter))
    }
    /// The same with a level that somebody else built.
    pub(crate) fn with_level(gpu: &Gpu, r: &mut Renderer, level: crate::world::level::build::Level) -> Self {
        let chapter = level.chapter;
        let mut ph = Physics::new();
        let world = World::with_level(gpu, r, &mut ph, level);
        ph.step(STEP);
        let c = world.checkpoints[0];
        let mut ui = Ui::new(gpu, r);
        ui.chapter = chapter;
        let mut enemies = Enemies::new(gpu, r);
        enemies.enlist(gpu, r, &world.spawns);
        if matches!(world.chapter(), Chapter::Mine | Chapter::Orrery | Chapter::Lagoon) { enemies.load_mixed_nest(gpu, r); }
        if matches!(world.chapter(), Chapter::Necropolis | Chapter::Basalt | Chapter::Keep) { enemies.load_dunes(gpu, r); }
        enemies.prepare(&world);
        Self { trip: None, studio: None, enemies, combat: Combat::new(gpu, r), kaia: Kaia::new(gpu, r), ui, anim: Animator::new(),
            player: Player::new(c.pos, c.yaw), cam: CameraRig::new(c.yaw), world, ph, checkpoint: 0, particles: Default::default(),
            time: 0.0, acc: 0.0, motion: Motion::default(), slowmo: 0.0, hitstop: 0.0, hurt: 0.0, fade: 1.0, dead_t: 0.0, mood: Reader::default(), voice: Voice::default(), voice_gain: 1.0, stats: Stats::default(), pending: Input::default(), grass: None }
    }

    /// Jumps to a checkpoint with a consistent world (also used by tests).
    pub fn warp(&mut self, id: u32) {
        let c = self.world.checkpoints.iter().copied().find(|c| c.id == id).unwrap_or(self.world.checkpoints[0]);
        self.checkpoint = c.id;
        self.world.restore(c.id, &mut self.ph);
        self.enemies.restore_pocket(self.enemies.pocket());
        if self.world.chapter().open() || self.ui.settings().passport.cleared(self.world.chapter()) {
            self.enemies.reset_open(c.id, &self.world.fights(true), &self.world.fights(false))
        } else { self.enemies.reset(c.id) }
        self.ph.step(STEP);
        self.player.respawn(c.pos, c.yaw);
        if self.world.chapter() == Chapter::Home { self.player.medkits = 0; }
        if self.world.achieved(crate::world::level::build::Flag::WharfWon) && !self.player.arms.blunderbuss {
            self.player.arms = Arsenal::won(Arsenal::FIRST);
            self.ui.keep_blunderbuss(self.progress(None));
        }
        self.combat.reset_actions();
        self.pending = Input::default();
        self.cam.snap(c.pos, c.yaw);
        self.kaia.reset_physics();
        self.dead_t = 0.0; self.slowmo = 0.0; self.hitstop = 0.0; self.fade = 1.0;
        (self.acc, self.motion) = (0.0, Motion::default());
    }

    pub fn new_game(&mut self) {
        let c = self.world.checkpoints[0];
        self.player = Player::new(c.pos, c.yaw);
        if self.world.chapter() == Chapter::Home {
            self.ui.house = Default::default();
            self.world.start_visit(self.ui.settings().visit(), &mut self.ph);
        } else if self.ui.settings().blunderbuss { self.player.arms = Arsenal::won(Arsenal::FIRST) }
        self.stats = Stats::default();
        self.world.renew();
        self.enemies.forget();
        if self.world.chapter() == Chapter::Necropolis {
            self.enemies.restore_pocket(Some(crate::enemies::Pocket::dunes(self.ui.settings().passport.slot)));
        }
        if self.world.chapter() == Chapter::Harbour {
            self.enemies.restore_pocket(Some(crate::enemies::Pocket::shed(self.ui.settings().passport.slot, 1)));
        }
        self.warp(c.id);
    }
    pub fn stats(&self) -> Stats { self.stats }

    fn progress(&self, left: Option<u64>) -> Run {
        let p = &self.player;
        Run {
            chapter: self.world.chapter(),
            layout: u8::from(self.world.chapter() == Chapter::Harbour),
            visited: self.world.visited(),
            defeated: self.enemies.defeated,
            pocket: self.enemies.pocket(),
            deeds: self.world.deeds(),
            checkpoint: self.checkpoint,
            gems: p.gems,
            secrets: p.secrets,
            medkits: p.medkits,
            loads: p.arms.loads,
            taken: self.world.taken(),
            stats: self.stats,
            anew: self.ui.run_of(self.world.chapter()).is_some_and(|r| r.anew),
            left,
        }
    }
    fn resume(&mut self, run: &Run) {
        self.world.renew();
        if run.chapter == Chapter::Prologue && self.ui.settings().passport.cleared(run.chapter) && !run.anew {
            self.world.revisit_aethra();
        }
        self.world.restore_deeds(run.checkpoint, &run.deeds, &mut self.ph);
        self.world.remember(&run.visited);
        self.enemies.forget();
        self.enemies.defeated = run.defeated;
        if run.chapter == Chapter::Keep {
            self.enemies.restore_pocket(Some(run.pocket.unwrap_or_else(crate::enemies::Pocket::cloister)));
        }
        if run.chapter == Chapter::Lagoon {
            self.enemies.restore_pocket(Some(run.pocket.unwrap_or_else(crate::enemies::Pocket::baths)));
        }
        if run.chapter == Chapter::Orrery {
            self.enemies.restore_pocket(Some(run.pocket.unwrap_or_else(crate::enemies::Pocket::fold)));
        }
        if run.chapter == Chapter::Basalt {
            self.enemies.restore_pocket(Some(run.pocket.unwrap_or_else(crate::enemies::Pocket::coast)));
        }
        if run.chapter == Chapter::Mine {
            self.enemies.restore_pocket(Some(run.pocket.unwrap_or_else(crate::enemies::Pocket::mine)));
        }
        if run.chapter == Chapter::Necropolis {
            self.enemies.restore_pocket(run.pocket.or_else(|| Some(crate::enemies::Pocket::dunes(self.ui.settings().passport.slot))));
        }
        if run.chapter == Chapter::Harbour {
            self.enemies.restore_pocket(run.pocket.or_else(|| Some(crate::enemies::Pocket::shed(self.ui.settings().passport.slot, 1))));
        }
        self.player.arms = if self.ui.settings().blunderbuss { Arsenal::won(run.loads) } else { Arsenal::default() };
        self.world.set_taken(&run.taken);
        (self.player.gems, self.player.secrets, self.player.medkits) = (run.gems, run.secrets, run.medkits.max(1));
        self.stats = run.stats;
        self.warp(run.checkpoint);
        // Restarting after a fall offers a recovery kit. Loading an existing
        // expedition must preserve the inventory, even if she used the last one.
        if matches!(run.chapter, Chapter::Harbour | Chapter::Necropolis | Chapter::Canopy | Chapter::Pass | Chapter::Roots | Chapter::Mine | Chapter::Basalt | Chapter::Orrery | Chapter::Lagoon | Chapter::Keep) && run.begun() {
            self.player.medkits = run.medkits;
        }
    }

    fn travel(&mut self, to: Chapter, why: Trip, req: &mut Vec<Request>) {
        self.trip = Some(why);
        req.push(Request::Travel(to))
    }
    /// Skips the menu and starts the chapter that is loaded.
    pub fn start_here(&mut self) {
        self.new_game();
        self.ui.screen = Screen::Play;
        self.ui.open_chapter()
    }
    /// The first moment in a chapter that was loaded for `why`.
    pub fn arrive(&mut self, why: Trip) {
        // A visit that was suspended earlier is over now.
        self.ui.mark_home(None);
        match why {
            Trip::Home => {
                if self.world.chapter() != Chapter::Home { return }
                self.new_game();
                self.ui.welcome();
                self.ui.open_chapter()
            }
            Trip::NewGame => {
                self.ui.new_slot();
                self.new_game();
                self.ui.land(self.progress(None), true);
                self.ui.open_chapter()
            }
            Trip::Expedition { run, fresh } => {
                if run.chapter != self.world.chapter() || !self.ui.settings().passport.unlocked() { return }
                self.new_game();
                self.resume(&run);
                // Whoever has slept in her own bed packs one thing more.
                if self.ui.spend_rest() && self.player.medkits < 5 {
                    self.player.medkits += 1;
                    self.ui.say("say.bed_packed");
                }
                self.ui.land(self.progress(None), fresh);
                if fresh && (run.anew || !self.ui.settings().passport.cleared(run.chapter)) { self.ui.open_chapter() }
            }
            Trip::Continue => if let Some(run) = self.ui.saved_run().cloned() { self.resume(&run) },
        }
        self.ui.screen = Screen::Play
    }

    /// Pauses and saves. `at`: the player went to another app and may come back; `None`: the game closes.
    pub fn leave(&mut self, at: Option<u64>) {
        if self.world.chapter() == Chapter::Home {
            self.ui.mark_home(at.filter(|_| self.ui.visiting()));
        } else if self.ui.in_game() {
            self.ui.mark_home(None);
            self.ui.set_run(Some(self.progress(at)))
        } else if let Some(run) = self.ui.saved_run().cloned() { self.ui.set_run(Some(Run { left: None, ..run })) }
        if self.ui.screen == Screen::Play { self.ui.screen = Screen::Pause }
        self.ui.save();
    }
    /// Android ends waiting apps when it needs their memory. After a short absence the player finds the game as it was, not the title.
    pub fn reopen(&mut self, now: u64) {
        if self.world.chapter() == Chapter::Home && self.ui.settings().recent_home(now) {
            self.ui.mark_home(None);
            self.new_game();
            self.ui.screen = Screen::Pause;
            return
        }
        if self.ui.settings().passport.on_map {
            // The title stays, with the house as she left it behind it.
            if self.world.chapter() == Chapter::Home { self.new_game() }
            return
        }
        const SHORT: u64 = 60 * 60;
        let here = self.world.chapter();
        let Some(run) = self.ui.saved_run().filter(|r| r.chapter == here && r.left.is_some_and(|t| now.saturating_sub(t) < SHORT)).cloned() else { return };
        self.resume(&run);
        self.ui.screen = Screen::Pause;
    }

    /// Real frame `dt`. Edge-triggered input is consumed by the first fixed step.
    pub fn update(&mut self, dt: f32, i: &Input, audio: &mut Audio) -> Vec<Request> {
        let mut req = vec![];
        let mut ev = vec![];
        let dt = dt.clamp(0.0, 0.1);
        let was_playing = self.ui.screen == Screen::Play;
        if self.ui.screen == Screen::Play && i.pause.pressed { self.ui.screen = Screen::Pause; ev.push(Event::Sfx(Sfx::UiAccept, self.player.pos)); }
        else if self.ui.screen == Screen::Play && i.map.pressed && self.ui.open_map() { ev.push(Event::Sfx(Sfx::UiAccept, self.player.pos)); }
        else { for a in self.ui.update(dt, i, &mut ev) { self.ui_action(a, audio, &mut req) } }

        let live = self.trip.is_none() && self.ui.live_backdrop();
        if live {
            let scale = if self.hitstop > 0.0 { 0.06 } else if self.slowmo > 0.0 { 0.35 } else { 1.0 };
            self.hitstop = (self.hitstop - dt).max(0.0);
            self.slowmo = (self.slowmo - dt).max(0.0);
            self.acc += dt * scale;
            let mut inp = if was_playing && self.ui.screen == Screen::Play { i.clone() } else { Input::default() };
            // The first step sees the whole turn since the last one, to tell a flick from slow aiming; the camera applies it once.
            let look = inp.look * self.cam.sensitivity;
            inp.look = look;
            if self.ui.screen == Screen::Play { inp.carry(&self.pending) }
            while self.acc > SLACK {
                self.acc -= STEP;
                // Only a picture between two steps needs both.
                let old = (self.acc < -SLACK).then(|| (self.scene(), (self.player.pos, self.player.tilt, self.player.lift), self.enemies.targets()));
                self.step(&inp, &mut ev);
                self.motion = old.map_or_else(Motion::default, |(f, player, targets)| Motion { player: Some(player), targets, ..Motion::between(f, &self.scene()) });
                inp.consume();
            }
            // The flick of the mouse was tuned without the turns of the frames between two steps.
            if inp.device != Device::Touch { inp.look = Vec2::ZERO }
            self.pending = inp.clone();
            inp.look = look;
            // The plate she pulls at counts more than whoever she aimed at.
            let lock = self.combat.focus_point().or_else(|| self.lock().map(|t| t.pos));
            // The camera moves with every frame, so it follows her as she is seen.
            let seen = self.seen_player();
            let real = (std::mem::replace(&mut self.player.pos, seen.0), std::mem::replace(&mut self.player.tilt, seen.1), std::mem::replace(&mut self.player.lift, seen.2));
            self.cam.update(dt, &inp, &self.player, lock, &self.world, &self.ph);
            (self.player.pos, self.player.tilt, self.player.lift) = real;
            let s = self.ui.settings();
            let hand = if self.ui.screen == Screen::Play && !s.reduced_motion { s.camera_motion.amount() } else { 0.0 };
            self.cam.carry(dt, &self.player, self.anim.gait(), self.late() * STEP, hand, &self.ph);
            // The title and the pages opened from it look around slowly.
            if !matches!(self.ui.screen, Screen::Play | Screen::Ending | Screen::Dead) { self.cam.yaw += dt * 0.05 }
        }
        if live { self.voice.update(dt) }
        if self.world.chapter() == Chapter::Home {
            self.world.home.inspect=match self.ui.house.panel{
                Some(crate::ui::home::Panel::Case(k))=>Some(k),
                _=>None,
            };
            self.world.home.turn=self.ui.home_turn();
            self.world.home.bookmark=self.ui.settings().home.bookmark;
        }
        let (mood, stings) = self.mood.read(dt, self.facts(), &ev);
        audio.score(mood, &stings);
        self.dispatch(ev, audio, &mut req);
        self.hurt = (self.hurt - dt * 1.6).max(0.0);

        let dying = self.player.state == MoveState::Dead || self.player.hp <= 0.0;
        if self.ui.screen == Screen::Play && dying {
            self.dead_t += dt;
            if self.dead_t > 2.2 { self.stats.deaths += 1; self.ui.screen = Screen::Dead }
        }
        let goal = if dying && self.dead_t > 1.4 { 1.0 } else { 0.0 };
        self.fade += (goal - self.fade) * (1.0 - (-dt * 3.5f32).exp());

        let d = (self.cam.cam.target - self.cam.cam.eye).normalize_or(Vec3::Z);
        audio.set_listener(self.cam.cam.eye, d.cross(Vec3::Y).normalize_or(Vec3::X));
        let eye = self.cam.cam.eye;
        audio.surroundings(Surroundings {
            indoors: self.world.env.indoor > 0.5,
            water: self.world.water_near(eye),
            fire: self.world.fire_near(eye),
        });
        audio.update(dt);
        req
    }

    fn ui_action(&mut self, a: UiAction, audio: &mut Audio, req: &mut Vec<Request>) {
        match a {
            // The house belongs to the time after the prologue. Older saves can still hold a visit from before.
            UiAction::Home if !self.ui.settings().passport.unlocked() => {}
            UiAction::Home => {
                if self.world.chapter() == Chapter::Home { self.arrive(Trip::Home) }
                else { self.travel(Chapter::Home, Trip::Home, req) }
            }
            UiAction::NewGame => {
                if self.world.chapter() == Chapter::Prologue { self.arrive(Trip::NewGame) }
                else { self.travel(Chapter::Prologue, Trip::NewGame, req) }
            }
            UiAction::Play { chapter, fresh } => {
                if self.trip.is_some() { return }
                let Some(run) = self.ui.settings().departure(chapter, fresh) else { return };
                let trip = Trip::Expedition { run: Box::new(run), fresh };
                if self.world.chapter() == chapter && self.ui.settings().passport.origin == chapter {
                    self.arrive(trip);
                } else { self.travel(chapter, trip, req) }
            }
            UiAction::ReturnMap => {
                // Leaving an expedition early also ends at the table. Without a safe copy she stays to try again.
                if self.ui.return_to_map(self.progress(None), false) { self.ui_action(UiAction::Home, audio, req) }
            }
            UiAction::Leave { chapter, fresh } => {
                if self.trip.is_some() { return }
                for next in self.ui.leave_for(self.progress(None), chapter, fresh) { self.ui_action(next, audio, req) }
            }
            UiAction::Resume => self.ui.screen = Screen::Play,
            // The menus have already moved on to `Screen::Play` by now.
            UiAction::Continue => {
                if self.ui.settings().passport.on_map { return self.ui_action(UiAction::Home, audio, req) }
                match self.ui.saved_run().cloned() {
                    Some(run) if run.chapter != self.world.chapter() => return self.travel(run.chapter, Trip::Continue, req),
                    Some(run) => { self.new_game(); self.resume(&run) },
                    None => {}
                }
                self.ui.screen = Screen::Play
            }
            UiAction::StartOver => {
                let chapter = self.world.chapter();
                self.ui.start_over(self.progress(None));
                self.ui_action(UiAction::Play { chapter, fresh: true }, audio, req)
            }
            UiAction::RestartCheckpoint if self.world.chapter()==Chapter::Home && self.world.home.lap.is_some()=>self.back_to_bell(),
            UiAction::RestartCheckpoint => { self.warp(self.checkpoint); self.ui.screen = Screen::Play }
            UiAction::QuitToTitle => { self.leave(None); self.new_game(); self.ui.screen = Screen::Title }
            UiAction::Exit => req.push(Request::Exit),
            UiAction::Video(v) => req.push(Request::Video(v)),
            UiAction::Volume { music, sfx, voice } => {
                // The engine mixes her voice into the effects: her lines make up for the difference, so the effects never go quite silent.
                let sfx = if voice > 0.0 { sfx.max(0.02) } else { sfx };
                self.voice_gain = (voice / sfx.max(0.02)).powi(2);
                audio.volumes(music, sfx)
            }
            UiAction::Sensitivity(s) => self.cam.sensitivity = s,
            UiAction::InvertY(b) => self.cam.invert_y = b,
            UiAction::Language(l) => crate::i18n::set(l),
        }
    }

    /// What the music should know about this frame.
    fn facts(&self) -> Facts {
        let p = &self.player;
        let chest = p.chest();
        const FAR: f32 = 40.0;
        Facts {
            // Her gramophone knows only one song.
            title: self.ui.screen == Screen::Title || self.world.home.record && p.pos.distance(crate::world::level::home::RECORDS) < 17.0,
            ending: self.ui.screen == Screen::Ending,
            menu: !matches!(self.ui.screen, Screen::Play | Screen::Title | Screen::Ending),
            state: p.state,
            speed: p.vel.with_y(0.0).length(),
            hp: p.hp,
            drop: self.ph.ray(chest, Vec3::NEG_Y, FAR).map_or(FAR, |h| h.t),
            indoor: self.world.env.indoor > 0.5,
            hunted: self.enemies.in_combat(),
            near: self.enemies.targets().iter().filter(|t| t.pos.distance(chest) < NEAR).count(),
            boss: self.enemies.boss().map(|b| b.2.saturating_sub(1)),
        }
    }

    /// What a thumb could do right now; it decides which touch buttons there are.
    pub fn situation(&self) -> Option<Situation> {
        if self.ui.screen != Screen::Play { return None }
        const FAR: f32 = 40.0;
        let (p, c) = (&self.player, &self.combat);
        // While she stands only the rustling tells where the grass is, and she walks this far between two rustles.
        const PATCH: f32 = 1.8;
        let hide = if p.crouching { self.world.cover() > 0.1 } else { self.grass.is_some_and(|at| at.distance(p.pos) < PATCH) };
        let floor = self.ph.ray(p.pos + Vec3::Y * 0.3, Vec3::NEG_Y, FAR).map_or(FAR, |h| h.t - 0.3);
        Some(Situation {
            layout: Layout { full: self.ui.settings().touch == TouchLayout::Full, size: self.ui.settings().touch_size },
            state: p.state,
            prompt: c.prompt.or(p.prompt),
            grapple: p.grapple_at.is_some() && p.can_throw() || p.state == MoveState::Haul && !c.reeling(),
            prey: c.prey().is_some(),
            recharging: c.hook_recharge().is_some() || c.reeling(),
            burst: c.can_burst(p.state),
            finish: c.finisher(),
            hide,
            fight: self.threatened(),
            near: self.near_bag() || c.near || p.can_air_kick() || c.counter > 0.0
                || matches!(p.state, MoveState::Melee | MoveState::Haul | MoveState::Slide | MoveState::AirKick),
            hard_landing: p.falls_hard(floor),
            floor,
            hp: p.hp,
            medkits: p.medkits,
            arms: p.arms,
        })
    }

    /// For the triggers and the light of a DualSense, while she is in play.
    pub fn feel(&self) -> Option<Feel> {
        (self.ui.screen == Screen::Play && self.player.hp > 0.0).then(|| self.combat.feel(&self.player))
    }
    fn threatened(&self) -> bool {
        /// Enemies this close are a fight, or soon will be: the pistols lock on from here.
        const THREAT: f32 = 36.0;
        let near = || self.enemies.targets().iter().any(|t| t.pos.distance(self.player.chest()) < THREAT);
        self.world.home.drill.running() || self.at_range() || self.near_bag() || self.enemies.in_combat() || near()
    }

    /// Shots may come, and nobody is close enough to have to fight them hand to hand.
    fn under_fire(&self) -> bool {
        let close = |t: &Target| t.pos.distance(self.player.chest()) < 4.5;
        self.world.home.drill.running() || self.enemies.in_combat() && !self.enemies.targets().iter().any(close)
    }

    /// A gamepad strikes and uses things with the same button. A prompt in front of her wins as long as nobody is at hand.
    fn sort_hands(&self, i: &Input) -> Input {
        let mut i = i.clone();
        if i.melee.pressed && i.interact.pressed {
            let prompt = self.combat.prompt.or(self.player.prompt).is_some_and(|k| crate::ui::uses_things(k));
            let busy = self.combat.near || self.combat.reeling() || self.combat.chain > 0 || matches!(self.player.state, MoveState::Melee | MoveState::AirKick);
            if prompt && !busy { i.melee = Btn::default() } else { i.interact.pressed = false }
        }
        i
    }

    /// One fixed simulation step.
    fn step(&mut self, i: &Input, ev: &mut Vec<Event>) {
        self.time += STEP;
        if self.ui.screen == Screen::Play && self.world.chapter() != Chapter::Home { self.stats.seconds += STEP; }
        self.world.guest = Presence { pos: self.player.pos, vel: self.player.vel, crouching: self.player.crouching };
        self.world.aboard(self.player.arms.blunderbuss, ev);
        self.world.torch = torch::aim(self.world.torch, &self.player, &self.cam.cam, STEP);
        self.enemies.torch = self.world.torch;
        self.world.weather.gloom = self.enemies.gloom();
        self.world.crowd = self.enemies.walkers();
        self.world.update(STEP, &mut self.ph, self.player.pos, self.enemies.standing(&self.world.fight_zones()), ev);
        self.ph.step(STEP);
        // A boss may beat its wings at her.
        let gale = self.enemies.gale(&self.ph);
        self.world.gale += gale;
        self.world.wind += gale * 0.8;
        // She waits while the title card of the chapter hides her.
        let (still, hidden) = (Input::default(), self.ui.curtain() > 0.6 || self.world.steering(i));
        let sorted = self.sort_hands(if hidden { &still } else { i });
        let i = &sorted;
        self.player.agility.configure(self.ui.settings().sprint);
        self.player.comfort.kit = Kit::of(self.ui.settings().clothes);
        let calm = !self.enemies.in_combat();
        self.combat.marks = if calm { self.world.shot_marks() } else { vec![] };
        self.combat.loose = if calm { self.world.breakables_near(self.player.pos, 18.0) } else { vec![] };
        let view = (self.cam.cam.target - self.cam.cam.eye).normalize_or(Vec3::Z);
        let aiming = calm && (i.aim.held || i.fire.held || self.combat.aim.is_some());
        let skip = (self.player.chest() - self.cam.cam.eye).dot(view).max(0.0) + 0.6;
        self.combat.sight = if aiming { self.world.loose_sight(self.cam.cam.eye, view, skip) } else { None };
        let free = calm && self.player.grapple_at.is_none() && self.player.on_ground();
        self.combat.hook = if free { self.world.hook_mark(self.player.chest(), self.cam.cam.eye, view, &self.ph) } else { None };
        self.player.wary = self.threatened();
        self.player.hunted = self.under_fire();
        self.enemies.extra = self.world.home.drill.targets();
        self.combat.props = self.near_bag().then(|| self.bag()).into_iter().collect();
        self.combat.perils = self.world.perils(self.player.pos, 11.0);
        self.combat.update(STEP, i, &mut self.player, &self.cam.cam, &mut self.enemies, &self.ph, ev);
        self.world.strike_marks(ev);
        if let Some(at) = self.combat.tugged.take() { self.world.pull_mark(at, ev) }
        self.player.update(STEP, i, self.cam.yaw, self.combat.aim, &mut self.world, &mut self.ph, ev);
        if self.world.chapter() == Chapter::Home { self.visit_step(i,ev); }
        if calm && !hidden && !self.ui.talking() && let Some(line) = self.player.comfort.remark() { ev.push(Event::Say(line)) }
        if let Some(old) = self.enemies.pocket() {
            let manual = !hidden && self.player.state == MoveState::Ground && self.ui.screen == Screen::Play;
            use crate::world::level::build::Flag;
            let docked = match self.world.chapter() {
                Chapter::Roots => true,
                Chapter::Keep => true,
                Chapter::Lagoon => self.world.achieved(Flag::Diversion),
                Chapter::Orrery => self.world.achieved(Flag::MoonAligned),
                Chapter::Basalt => self.world.achieved(Flag::RibCart),
                Chapter::Mine => self.world.achieved(Flag::PumpDrain),
                Chapter::Necropolis => self.world.achieved(Flag::Shadow),
                _ => self.world.achieved(Flag::BoatDocked),
            };
            self.enemies.watch_pocket(STEP, self.player.pos, manual, docked, &self.ph, ev);
            if self.enemies.pocket() != Some(old) {
                ev.push(Event::Progress(self.world.current_checkpoint()));
            }
        }
        self.enemies.tucked = self.player.tucked();
        self.enemies.update(STEP, self.player.pos, &self.world, &self.ph, ev);
        self.world.set_rubble(self.enemies.rubble(), &mut self.ph);
        // Block only direct weapon strikes. Spikes, gunfire and shockwaves still hurt.
        let hits: Vec<_> = ev.iter().filter_map(|e| match *e {
            Event::HurtPlayer { amount, from, melee } => Some((amount, from, melee)),
            _ => None,
        }).collect();
        ev.retain(|e| !matches!(e, Event::HurtPlayer { .. }));
        for (amount, from, melee) in hits {
            let before = self.player.hp;
            self.combat.receive(&mut self.player, &mut self.enemies, amount, from, melee, ev);
            if self.player.hp < before { self.hurt = 1.0 }
        }
        for (kind, at) in self.world.smash(self.player.rush(), |at, half| self.combat.contact(at, half), &mut self.ph, ev) {
            self.enemies.leave(kind, at);
        }
        let shots = [std::mem::take(&mut self.combat.flights), self.enemies.flights()].concat();
        for (kind, at) in self.world.stir(self.player.rush(), |at, half| self.combat.contact(at, half), &shots, ev) {
            self.enemies.leave(kind, at);
        }
        for (id, vel) in self.world.bumps() {
            self.enemies.flinch(*id, *vel);
        }
        self.world.hear(ev);
        self.notice_grass(ev);
        let (pos, rot) = (self.player.shown(), self.player.rot());
        self.anim.set_dialogue(self.ui.speech());
        self.anim.crouching = self.player.crouching;
        self.anim.long_gun = self.combat.long(&self.player);
        self.enemies.loads = self.player.arms.blunderbuss;
        let (w, ph) = (&self.world, &self.ph);
        self.anim.update_on(STEP, pos, rot, &self.player.anim, &|p| w.floor_near(p, ph));
        self.combat.armed = self.anim.armed;
        self.kaia.look_at(self.player.anim.look_at);
        self.kaia.hang_at(&self.player.anim, rot);
        // The helm and both hands share one axle. Keep the cutaway in
        // ship space without moving the controller or a saved landing.
        if let Some((feet, yaw, angle)) = self.world.helm() {
            self.kaia.look_at(Some(feet + yaw * vec3(0., 1.78, 12.)));
            self.kaia.update(STEP, feet, yaw, &self.anim.at_wheel(angle), &self.anim.face, self.world.wind);
        } else {
            self.kaia.rest_on(self.player.couch());
            self.kaia.update(STEP, pos, rot, &self.anim.pose, &self.anim.face, self.world.wind);
        }
        if let Some(drop) = self.kaia.water(STEP, self.world.wind, self.world.water_contact(pos)) {
            let velocity = self.player.vel.clamp_length_max(5.0) * 0.76 - Vec3::Y * 0.43;
            ev.push(Event::Burst(Burst::Drip, drop, velocity));
        }
        let feet = self.anim.footsteps.iter().map(|&f| {
            self.kaia.bone(["leftToes", "rightToes"][f as usize]).transform_point3(vec3(0.0, -0.076, 0.0))
        });
        self.player.animated_footsteps(feet, &self.world, ev);
        self.particles.update(STEP);
        for e in ev.iter() {
            if let Event::Burst(b, p, d) = e { self.particles.burst(*b, *p, *d) }
        }
        ev.retain(|e| !matches!(e, Event::Burst(..)));
    }

    /// High grass tells where it is by rustling at her knees. Animals rustle on the ground.
    fn notice_grass(&mut self, ev: &[Event]) {
        let hers = |e: &Event| matches!(e, Event::Sfx(Sfx::Rustle, at) if at.distance(self.player.pos + Vec3::Y * 0.6) < 0.4);
        if ev.iter().any(hers) { self.grass = Some(self.player.pos) }
    }

    fn dispatch(&mut self, ev: Vec<Event>, audio: &mut Audio, req: &mut Vec<Request>) {
        let mut cleared = false;
        let mut persist = false;
        for e in ev { match e {
            Event::Sfx(s, p) => {
                if self.world.chapter() != Chapter::Home {
                    match s { Sfx::Shot => self.stats.shots += 1, Sfx::ShotHit => self.stats.hits += 1, _ => {} }
                }
                audio.play(s, p);
                if let Some(l) = self.voice.react(s, p, self.player.pos) { audio.say(Line { gain: l.gain * self.voice_gain, ..l }, self.player.chest()) }
            }
            Event::Clatter { sound, at, gain, pitch } => audio.knock(sound, at, gain, pitch),
            Event::Shake(a) => self.cam.shake(a),
            Event::Rumble(s, t) => req.push(Request::Rumble(s, t)),
            Event::EnemyDied(id) => {
                self.stats.kills += 1;
                if self.world.chapter() == Chapter::Harbour {
                    if self.enemies.remember(id) == Some(crate::world::SpawnKind::Captain) {
                        self.world.captain_fell();
                    }
                    persist = true;
                }
            }
            Event::Checkpoint(id) | Event::Progress(id) => { self.checkpoint = id; persist = true }
            Event::Say(l) => self.ui.say(l),
            Event::Hint(l) => if self.world.chapter() != Chapter::Prologue || !self.ui.settings().passport.unlocked() { self.ui.hint(l) },
            Event::Pickup(p) => {
                persist |= matches!(self.world.chapter(), Chapter::Harbour | Chapter::Necropolis | Chapter::Canopy | Chapter::Pass | Chapter::Roots | Chapter::Mine | Chapter::Basalt | Chapter::Orrery | Chapter::Lagoon | Chapter::Keep);
                match p { Pickup::Gem => self.player.gems += 1, Pickup::Medkit => self.player.medkits = (self.player.medkits + 1).min(5),
                Pickup::Secret => {
                    self.player.secrets = (self.player.secrets + 1).min(self.world.secrets());
                    persist = true;
                }
                Pickup::Loads => self.player.arms.fill(2),
                Pickup::Blunderbuss => if !self.player.arms.blunderbuss { self.player.arms = Arsenal::won(Arsenal::FIRST); self.ui.keep_blunderbuss(self.progress(None)); self.ui.hint("combat.hint_blunderbuss") } } },
            Event::Unhint(l) => self.ui.unhint(l),
            Event::HitStop(t) => self.hitstop = self.hitstop.max(t),
            Event::SlowMo(t) => self.slowmo = self.slowmo.max(t),
            Event::RelicTaken => cleared = true,
            Event::Trigger(_) | Event::HitEnemy { .. } | Event::Struck(..) | Event::HurtPlayer { .. } | Event::Burst(..) | Event::Swing { .. } => {}
        } }
        // One commit after all simultaneous pickups have updated the inventory.
        if self.ui.screen == Screen::Play && self.world.chapter() != Chapter::Home {
            if cleared {
                self.ui.stats = Some(self.stats);
                self.ui.return_to_map(self.progress(None), true);
            } else if persist { self.ui.set_run(Some(self.progress(None))) }
        }
    }

    /// The part of a step by which the picture is behind the simulation, 0..1.
    fn late(&self) -> f32 { (-self.acc / STEP).clamp(0.0, 1.0) }
    /// Position, tilt and lift of Kaia in the picture.
    fn seen_player(&self) -> (Vec3, Quat, f32) {
        let (pos, tilt, lift, late) = (self.player.pos, self.player.tilt, self.player.lift, self.late());
        match self.motion.player { Some((p, t, l)) if p.distance(pos) < 1.0 => (pos.lerp(p, late), tilt.slerp(t, late), lift + (l - lift) * late), _ => (pos, tilt, lift) }
    }
    /// The enemy she aims at, where the picture shows it.
    fn lock(&self) -> Option<Target> {
        let id = self.combat.locked?;
        let now = self.enemies.targets().into_iter().chain(self.combat.marks.iter().copied()).find(|t| t.id == id)?;
        let old = self.motion.targets.iter().find(|t| t.id == id && t.pos.distance(now.pos) < 1.0).unwrap_or(&now);
        Some(Target { pos: now.pos.lerp(old.pos, self.late()), ..now })
    }

    /// The world as of the last step.
    fn scene(&self) -> Frame {
        let (camera, roll) = self.cam.picture();
        let mut f = Frame { time: self.time, camera, env: self.world.env, player_pos: self.player.pos, ..Default::default() };
        self.world.direct_view(&mut f.camera, self.ui.settings().reduced_motion);
        if self.world.chapter() == Chapter::Roots && f.camera.eye.distance(camera.eye) > 3.0 {
            // A view from elsewhere has the light of that place, even while she stands in a cave.
            f.env = self.world.light_at(f.camera.eye);
        }
        // Nobody holds the camera of a cutaway.
        f.roll = roll * (1.0 - f.camera.eye.distance(camera.eye) * 2.0).max(0.0);
        if self.player.state == MoveState::Swim {
            f.swim_speed = self.player.vel.length();
        }
        let inspecting = self.world.chapter() == Chapter::Home && self.home_camera(&mut f.camera);
        self.world.draw(&mut f);
        if inspecting {
            f.roll = 0.0;
            f.player_pos = f.camera.target;
            return f;
        }
        if let Some(xf) = self.world.passage() {
            let mut kaia = self.kaia.draw(0.);
            for bone in &mut kaia.palette {
                *bone = xf * *bone;
            }
            kaia.head_fwd = xf.transform_vector3(kaia.head_fwd);
            f.skinned.push(kaia);
            f.player_pos = xf.transform_point3(self.player.pos);
            // Pollen, exhaust and the eruption are emitted in world space,
            // so they keep their positions through the final journey.
            if !matches!(self.world.chapter(), Chapter::Canopy | Chapter::Mine | Chapter::Basalt | Chapter::Roots) {
                f.particles.clear();
            }
            return f;
        }
        if self.world.on_watch() {
            self.enemies.show_captain(&mut f);
        }
        self.enemies.draw(&mut f);
        self.combat.draw(&self.kaia, &self.player, &mut f);
        if let Some(t) = &self.world.torch { torch::draw(t, &mut f) }
        f.skinned.push(self.kaia.draw((self.hurt - 0.75).max(0.0) * 1.4));
        self.particles.draw(&mut f);
        self.breath(&mut f);
        f
    }

    /// Out in the cold her breath shows. It comes faster when she is tired.
    fn breath(&self, f: &mut Frame) {
        let cold = ((-0.22 - self.world.exposure.warmth) * 2.4).clamp(0.0, 1.0);
        if cold == 0.0 || f.immersion > 0.0 || matches!(self.player.state, MoveState::Swim | MoveState::Dead) { return }
        let out = (self.time * if self.player.agility.stamina < 0.6 { 0.55 } else { 0.3 }).fract() * 2.2;
        if out >= 1.0 { return }
        let head = self.kaia.bone("head");
        let way = yaw_dir(self.player.yaw);
        for k in 0..4 {
            let age = out - k as f32 * 0.09;
            if age <= 0.0 { continue }
            let pos = head.transform_point3(Vec3::ZERO) + Vec3::Y * (0.045 + 0.12 * age) + way * (0.13 + 0.34 * age) + self.world.wind * 0.05 * age;
            f.particles.push(Particle { pos, size: 0.025 + 0.085 * age, rot: k as f32 * 1.7, color: vec4(0.93, 0.96, 1.0, 0.2 * cold * (1.0 - age) * (age * 8.0).min(1.0)), sprite: Sprite::Soft, additive: false, stretch: Vec3::ZERO });
        }
    }

    /// Called on the render thread after the menu has handled input.
    pub(crate) fn fit_clothes(&mut self,gpu:&Gpu,r:&mut Renderer) {
        if self.kaia.wear(gpu,r,self.ui.settings().clothes) {
            // A joint of the old clothes must not blend into another one of the new.
            self.motion.skinned.clear();
        }
        self.kaia.soft_body(self.ui.settings().body_physics);
        if self.ui.fitting().is_some() && self.studio.is_none(){
            self.studio=Some(crate::character::Studio::new(gpu,r));
        }
    }

    pub fn frame(&mut self, size: (u32, u32), touch: &TouchView, device: Device) -> Frame {
        if let (Some(preview),Some(studio))=(self.ui.fitting(),&mut self.studio) {
            let aspect=size.0 as f32/size.1.max(1) as f32;
            let mut f=studio.show(&self.kaia,preview,aspect);
            self.ui.draw(&mut f.ui,aspect,&Hud::default(),touch,device);
            return f;
        }
        let mut f = self.scene();
        self.motion.rewind(self.late(), &mut f);
        f.time -= self.late() * STEP;
        // Keep the shadow and light origin aboard a moving vehicle.
        if self.world.passage().is_none() && self.ui.house.panel.is_none() {
            let (at, _, lift) = self.seen_player();
            f.player_pos = at + Vec3::Y * lift;
        }
        (f.hurt, f.fade, f.slowmo) = (self.hurt, self.fade.max(self.ui.curtain()).max(self.ui.house.night), if self.slowmo > 0.0 { 1.0 } else { 0.0 });
        let aspect = size.0 as f32 / size.1.max(1) as f32;
        // Marks lie on what the picture shows, not where the steady camera would have it.
        let (camera, roll) = self.cam.picture();
        let mark = |p: Vec3| project(&camera, aspect, p).map(|q| {
            let middle = vec2(360.0 * aspect, 360.0);
            middle + Vec2::from_angle(-roll).rotate(q - middle)
        });
        let lock = self.lock().and_then(|t| mark(t.pos).map(|p| (p, t.hp)));
        let a = &self.player.agility;
        let stamina = (a.stamina < 1.0 || a.wants_sprint()).then_some((a.stamina, a.exhausted, a.wants_sprint()));
        let incoming = if self.player.on_ground() && self.player.invulnerable <= 0.0 && a.can_parry()
            && matches!(self.player.state, MoveState::Ground | MoveState::Land | MoveState::Melee | MoveState::Slide) {
            self.enemies.incoming(&self.ph).and_then(|(crown, left)| {
                let seen = |at: &Vec2| at.cmpgt(Vec2::splat(44.0)).all() && at.cmplt(vec2(720.0 * aspect - 44.0, 640.0)).all();
                // Out of the picture or behind the lens: beside her, on the side from which it comes.
                let beside = || self.player.pos + Vec3::Y * 1.1 + (crown - self.player.pos).with_y(0.0).normalize_or_zero() * 1.15;
                mark(crown + Vec3::Y * 0.54).filter(seen).or_else(|| mark(beside())).map(|at| (at, left))
            })
        } else { None };
        let hook = self.combat.hook_recharge().or((self.combat.prey().is_some() || self.combat.reeling()).then_some(1.0)).filter(|_| self.enemies.in_combat());
        let hud = Hud { cutaway: self.world.cutaway(), can_release: self.player.can_release(), depth: self.player.depth(&self.world), air: (self.world.chapter() != Chapter::Home && self.player.state == MoveState::Swim).then_some(self.player.air), stamina, strain: self.player.comfort.chill - self.player.comfort.swelter, damp: self.player.comfort.load(), slide_recharge: a.slide_recharge(), hook, prey: self.combat.prey().and_then(mark), incoming, chain: self.combat.chain, chain_time: self.combat.chain_time, counter: self.combat.counter, earned: self.combat.earned(),
            hp: self.player.hp, medkits: self.player.medkits, arms: self.player.arms, gems: self.player.gems, secrets: self.player.secrets, secrets_total: self.world.secrets(), focus: self.combat.focus,
            heat: self.combat.gauge(&self.player), prompt: self.combat.prompt.or(self.player.prompt), objective: self.world.objective, boss: self.giant(), armour: self.enemies.armour(), lock, cover: self.world.cover(),
            fight: self.enemies.in_combat(), reticle: self.combat.aim.is_some() && self.player.state != MoveState::Melee };
        self.ui.grapple_mark = match self.world.chapter() {
            Chapter::Basalt | Chapter::Orrery | Chapter::Lagoon | Chapter::Keep => None,
            _ => self.player.grapple_at.and_then(mark),
        }.or_else(|| self.combat.hook.and_then(mark));
        self.ui.draw(&mut f.ui, aspect, &hud, touch, device);
        f
    }
}

pub fn view_proj(c: &Camera, aspect: f32) -> Mat4 {
    use glam::camera::rh::{proj::directx::perspective, view::look_at_mat4};
    // wgpu clip space follows the DirectX convention: Y up, Z in 0..1.
    perspective(c.fov_y, aspect, c.near, c.far) * look_at_mat4(c.eye, c.target, Vec3::Y)
}
/// World -> virtual UI pixels; `None` when behind the camera.
pub fn project(c: &Camera, aspect: f32, p: Vec3) -> Option<Vec2> {
    let q = view_proj(c, aspect) * p.extend(1.0);
    (q.w > 0.01).then(|| vec2((q.x / q.w * 0.5 + 0.5) * 720.0 * aspect, (0.5 - q.y / q.w * 0.5) * 720.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::Quality;

    #[test]
    fn counters_the_first_pair_in_the_clearing_without_firing() {
        let Ok(gpu) = Gpu::new(None, (64, 64)) else { return eprintln!("no GPU: skipped") };
        let mut r = Renderer::new(&gpu, Quality::Low);
        let (mut g, mut audio) = (Game::new(&gpu, &mut r, Chapter::Prologue), Audio::new(None));
        g.ui.screen = Screen::Play;
        g.warp(3);
        // Sprint through the middle of the approach, then wait for the first blade, turn it aside and answer.
        let path = crate::app::Script::parse("0-150:mv=0,1;42-107:sprint").unwrap();
        let tap = Btn { held: true, pressed: true, released: false };
        let (mut parried, mut chain, mut warned, mut beat) = (false, 0, false, 0);
        for n in 0..1500 {
            let mut i = path.at(n);
            let due = g.enemies.incoming(&g.ph).map(|(_, left)| left);
            warned |= due.is_some();
            beat = (beat + 1) % 14;
            if due.is_some_and(|left| left < 0.10) { i.guard = tap } else if parried && beat == 0 { i.melee = tap }
            g.update(STEP, &i, &mut audio);
            parried |= g.combat.counter > 0.0;
            chain = chain.max(g.combat.chain);
            assert!(!g.combat.fired);
            if parried && !g.enemies.in_combat() { break }
        }
        assert!(warned && parried && chain >= 9, "warning {warned}, parry {parried}, chain {chain}");
        assert!(!g.enemies.in_combat(), "both are down");
        // The pair outlasts these blows, so the last one may be answered.
        assert!(g.player.hp > 0.8, "{}", g.player.hp);
        g.warp(0);
        assert_eq!((g.combat.chain, g.combat.counter, g.player.agility.stamina), (0, 0.0, 1.0));
    }

    #[test]
    fn wading_then_walking_under_the_first_waterfall_wets_different_parts() {
        let Ok(gpu) = Gpu::new(None, (64, 64)) else { return eprintln!("no GPU: skipped") };
        let mut r = Renderer::new(&gpu, Quality::Low);
        let (mut g, mut audio) = (Game::new(&gpu, &mut r, Chapter::Prologue), Audio::new(None));
        g.ui.screen = Screen::Play;
        g.warp(0);
        let path = crate::app::Script::parse(concat!(
            "0-298:mv=0,1;299-329:mv=0.86,0.6;330-433:mv=0,1;434-482:mv=1,0;",
            "494-523:look=0.089,0.002;553-620:mv=-0.48,-0.88;689-802:mv=0.55,0.84"
        )).unwrap();
        let run = |g: &mut Game, audio: &mut Audio, steps: std::ops::Range<u32>| {
            for n in steps {
                g.update(STEP, &path.at(n), audio);
            }
            g.kaia.draw(0.0).wet.unwrap()
        };
        let legs = run(&mut g, &mut audio, 0..530);
        assert!(legs[1].iter().any(|&v| v > 0.95));
        assert!(legs[14..].iter().flatten().all(|&v| v == 0.0));
        let soaked = run(&mut g, &mut audio, 530..685);
        for rows in [&soaked[14..17], &soaked[19..23], &soaked[31..]] {
            assert!(rows.iter().flatten().any(|&v| v > 0.55), "spray missed {rows:?}");
        }
        let after = run(&mut g, &mut audio, 685..800);
        assert!(after[19..23].iter().flatten().any(|&v| v > 0.45));
        g.warp(0);
        assert!(g.kaia.draw(0.0).wet.is_none());
    }

    /// Holding forward must not bend the path: only the player turns the view.
    #[test]
    fn the_view_stays_where_it_is_and_a_new_game_is_new() {
        let Ok(gpu) = Gpu::new(None, (64, 64)) else { return eprintln!("no GPU: skipped") };
        let mut r = Renderer::new(&gpu, Quality::Low);
        let (mut g, mut audio) = (Game::new(&gpu, &mut r, Default::default()), Audio::new(None));
        g.ui.screen = Screen::Play;
        g.warp(5);
        let (yaw, idle) = (g.cam.yaw, Input::default());
        (0..180).for_each(|_| drop(g.update(STEP + 1e-6, &idle, &mut audio)));
        assert!((g.cam.yaw - yaw).abs() < 0.01, "turned by {}", g.cam.yaw - yaw);

        let crouch = Input { crouch: Btn { held: true, ..Default::default() }, ..Default::default() };
        (0..10).for_each(|_| drop(g.update(STEP + 1e-6, &crouch, &mut audio)));
        assert!(g.anim.crouching);

        g.world.set_taken(&[0, 1]);
        g.new_game();
        assert!(g.world.taken().is_empty());
    }

    /// Whoever else is still standing, here or anywhere in the town: with the captain the fight is over, it is saved, and the ship can be taken.
    #[test]
    fn a_lost_drop_is_reconciled_only_on_the_first_safe_landing() {
        use crate::world::level::build::Flag::*;
        let Ok(gpu) = Gpu::new(None, (64, 64)) else { return eprintln!("no GPU: skipped") };
        let mut r = Renderer::new(&gpu, Quality::Lowest);
        let mut g = Game::new(&gpu, &mut r, Chapter::Harbour);
        let mut audio = Audio::new(None);
        g.ui.return_to_map(Run::default(), true);
        g.start_here();
        g.warp(8);
        g.player.pos = vec3(0., 0.1, 141.);
        for _ in 0..20 {
            g.update(STEP, &Input::default(), &mut audio);
        }
        let captain = g.enemies.captain().unwrap();
        g.dispatch(vec![Event::EnemyDied(captain)], &mut audio, &mut vec![]);
        let saved = g.ui.saved_run().unwrap().clone();
        assert!(saved.deeds.contains(&WharfWon) && !saved.deeds.contains(&ShipReady));
        assert!(!g.player.arms.blunderbuss);
        g.resume(&saved);
        for _ in 0..15 {
            g.update(STEP, &Input::default(), &mut audio);
        }
        assert!(g.player.arms.blunderbuss && g.world.achieved(ShipReady));
        assert_eq!(g.player.arms.loads, Arsenal::FIRST);
        assert!(g.enemies.captain().is_none());
        g.player.arms.loads = 1;
        let spent = g.progress(None);
        g.resume(&spent);
        assert_eq!(g.player.arms.loads, 1);
    }

    #[test]
    fn beating_the_captain_ends_the_port() {
        let Ok(gpu) = Gpu::new(None, (64, 64)) else { return eprintln!("no GPU: skipped") };
        let mut r = Renderer::new(&gpu, Quality::Low);
        let (mut g, mut audio) = (Game::new(&gpu, &mut r, Chapter::Harbour), Audio::new(None));
        g.ui.return_to_map(Run::default(), true);
        let mut run = |g: &mut Game, seconds: f32, i: &Input| (0..(seconds / STEP) as u32).for_each(|_| { g.player.hp = 1.0; drop(g.update(STEP + 1e-6, i, &mut audio)) });
        let idle = Input::default();
        g.new_game();
        g.ui.screen = Screen::Play;
        // Somebody of the street is after her as well.
        g.warp(1);
        run(&mut g, 0.2, &idle);
        let street = g.enemies.zones_for_test().into_iter().min().expect("somebody in the street");
        g.enemies.simulate(STEP, g.player.pos, None, &g.ph, &mut vec![Event::Trigger(street)]);
        g.player.pos = vec3(0.0, 0.1, 141.0);
        run(&mut g, 4.0, &idle);
        let captain = g.enemies.captain().expect("the captain is there");
        assert!(g.enemies.alive() >= 3 && !g.player.arms.blunderbuss && g.world.fights(true).is_empty());

        // Giving up before he is beaten brings no weapon.
        let before = g.progress(None);
        g.resume(&before);
        assert!(!g.player.arms.blunderbuss);
        g.player.pos = vec3(0.0, 0.1, 141.0);
        run(&mut g, 4.0, &idle);
        assert_eq!(g.enemies.captain(), Some(captain));

        g.enemies.simulate(STEP, g.player.pos, None, &g.ph, &mut vec![Event::HitEnemy { id: captain, amount: 1e5, at: g.player.pos, dir: Vec3::Z }]);
        run(&mut g, 0.2, &idle);
        assert!(!g.world.fights(true).is_empty(), "won with him");
        assert_eq!(g.checkpoint, 9, "and saved at once");
        run(&mut g, 6.0, &idle);
        assert_eq!((g.enemies.alive(), g.player.arms.blunderbuss), (0, true), "his crew has run away");

        // Whoever goes on from here has the weapon and nobody to beat again.
        let after = g.ui.saved_run().expect("saved").clone();
        assert_eq!((after.checkpoint, after.loads), (9, g.player.arms.loads));
        g.resume(&after);
        run(&mut g, 4.0, &idle);
        assert!(g.player.arms.blunderbuss && g.enemies.captain().is_none() && g.enemies.boss().is_none());

        // Spending the last load cannot cause a second grant.
        let spent = Run { loads: 0, medkits: 0, ..after.clone() };
        g.resume(&spent);
        run(&mut g, 1., &idle);
        assert!(g.player.arms.blunderbuss && g.player.arms.loads == 0 && g.player.medkits == 0);

        let table = g.world.usables.iter().find(|u| u.kind == crate::world::UseKind::Relic).expect("the page of the map").clone();
        assert!(table.enabled);
        g.player.respawn(table.pos + Vec3::Y * 0.05, dir_yaw(table.facing));
        run(&mut g, 0.5, &idle);
        run(&mut g, 0.05, &Input { interact: Btn { held: true, pressed: true, released: false }, ..Default::default() });
        run(&mut g, 6.0, &idle);
        assert_eq!(g.ui.screen, Screen::Play);
        let found = g.ui.saved_run().unwrap().clone();
        assert!(found.deeds.contains(&crate::world::level::build::Flag::ThirdPage));
        g.resume(&found);
        let sail =
            g.world.usables.iter().find(|u| matches!(u.kind, crate::world::UseKind::Port(crate::world::level::harbour::Control::Sail))).unwrap();
        g.player.respawn(sail.pos + Vec3::Y * 0.05, 0.);
        run(&mut g, 0.5, &idle);
        run(&mut g, 0.05, &Input { interact: Btn { held: true, pressed: true, released: false }, ..Default::default() });
        run(&mut g, 6.5, &idle);
        assert_eq!(g.ui.screen, Screen::Play, "the ship must finish its turn before the map");
        assert!(g.world.helm().is_some(), "Kaia should still be steering");
        run(&mut g, 3.5, &idle);
        assert!(g.world.helm().is_none());
        assert_eq!(g.ui.screen, Screen::Levels);
        let replay = g.ui.settings().departure(Chapter::Harbour, true).expect("revisit");
        assert!(replay.deeds.contains(&crate::world::level::build::Flag::WharfWon));
        g.arrive(Trip::Expedition { run: Box::new(replay), fresh: true });
        run(&mut g, 1.0, &idle);
        assert!(g.player.arms.blunderbuss && g.enemies.captain().is_none());
    }

    /// Mean change of her speed on the screen from one frame to the next, in pixels of the 720 lines.
    fn unevenness(g: &mut Game, audio: &mut Audio, dt: f32, frames: u32, i: &Input) -> f32 {
        let mut seen: Vec<Vec2> = vec![];
        for _ in 0..frames {
            g.update(dt, i, audio);
            let f = g.frame((1280, 720), &TouchView::default(), Device::KeyboardMouse);
            seen.push(project(&f.camera, 16.0 / 9.0, f.skinned[0].palette[0].transform_point3(Vec3::Y)).expect("in view"));
        }
        seen.windows(3).map(|p| (p[2] - 2.0 * p[1] + p[0]).length()).sum::<f32>() / (frames - 2) as f32
    }

    #[test]
    fn she_moves_evenly_at_every_frame_rate() {
        let Ok(gpu) = Gpu::new(None, (64, 64)) else { return eprintln!("no GPU: skipped") };
        let mut r = Renderer::new(&gpu, Quality::Low);
        let (mut g, mut audio) = (Game::new(&gpu, &mut r, Default::default()), Audio::new(None));
        g.ui.screen = Screen::Play;
        let aside = Input { mv: Vec2::X, ..Default::default() };
        for (fps, slow) in [(60.0, 0.0), (59.94, 0.0), (90.0, 0.0), (120.0, 0.0), (144.0, 0.0), (40.0, 0.0), (60.0, 9.0), (144.0, 9.0)] {
            g.warp(3);
            unevenness(&mut g, &mut audio, 1.0 / fps, fps as u32 / 2, &aside);
            g.slowmo = slow;
            let jolt = unevenness(&mut g, &mut audio, 1.0 / fps, fps as u32 / 3, &aside);
            assert!(g.player.vel.length() > 3.0 && jolt < 2.0, "{jolt:.2} px at {fps} fps, slow motion {slow}");
        }
    }

    /// Something gone or new does not confuse the rest.
    #[test]
    fn everything_keeps_its_way_between_two_steps() {
        let draw = |mesh, x: f32| Draw::new(MeshId(mesh), Mat4::from_translation(Vec3::X * x));
        let glow = |x: f32| Particle { pos: Vec3::X * x, size: 1.0, rot: 0.0, color: Vec4::ONE, sprite: Sprite::Soft, additive: true, stretch: Vec3::ZERO };
        let frame = |draws: &[Draw], glows: &[f32]| Frame { draws: draws.to_vec(), particles: glows.iter().map(|x| glow(*x)).collect(), ..Default::default() };
        let old = frame(&[draw(1, 0.0), draw(1, 5.0), draw(1, 10.0), draw(2, 3.0)], &[1.0, 2.0]);
        let new = frame(&[draw(1, 0.0), draw(1, 10.2), draw(2, 3.4)], &[1.1, 7.0]);
        let mut seen = new.clone();
        Motion::between(old, &new).rewind(0.5, &mut seen);
        let places: Vec<f32> = seen.draws.iter().map(|d| d.xf.w_axis.x).chain(seen.particles.iter().map(|p| p.pos.x)).collect();
        assert!(places.iter().zip([0.0, 10.1, 3.2, 1.05, 7.0]).all(|(a, b)| (a - b).abs() < 1e-4), "{places:?}");
    }

    /// A second game stands for the one that starts after Android ended the first.
    #[test]
    fn a_run_survives_the_end_of_the_process() {
        let Ok(gpu) = Gpu::new(None, (64, 64)) else { return eprintln!("no GPU: skipped") };
        let mut r = Renderer::new(&gpu, Quality::Low);
        let mut a = Game::new(&gpu, &mut r, Default::default());
        a.ui.screen = Screen::Play;
        a.warp(3);
        (a.player.gems, a.player.medkits) = (7, 1);
        a.world.set_taken(&[0, 2]);
        a.leave(Some(1000));
        assert_eq!(a.ui.screen, Screen::Pause);
        let run = a.ui.saved_run().cloned();

        let mut b = Game::new(&gpu, &mut r, Default::default());
        b.ui.set_run(run.clone());
        b.reopen(1000 + 2 * 60 * 60);
        assert_eq!(b.ui.screen, Screen::Title, "yesterday's game waits behind Continue");
        b.reopen(1060);
        assert_eq!((b.ui.screen, b.checkpoint, b.player.gems, b.player.medkits), (Screen::Pause, 3, 7, 1));
        assert_eq!(b.world.taken(), [0, 2]);

        b.leave(None);
        assert_eq!(b.ui.saved_run().map(|r| r.left), Some(None), "closed on purpose");
    }

    /// Chosen in the menu like a player does, after a new start and after leaving for the title.
    #[test]
    fn continue_goes_on_from_the_last_checkpoint() {
        let Ok(gpu) = Gpu::new(None, (64, 64)) else { return eprintln!("no GPU: skipped") };
        let mut r = Renderer::new(&gpu, Quality::Low);
        let mut audio = Audio::new(None);
        let mut g = Game::new(&gpu, &mut r, Default::default());
        let taken = [0, 2];
        g.ui.set_run(Some(Run { checkpoint: 4, gems: 7, secrets: 1, medkits: 2, taken: taken.to_vec(), ..Default::default() }));
        let confirm = Input { confirm: Btn { pressed: true, ..Default::default() }, ..Default::default() };
        let mut choose_first = |g: &mut Game| {
            for i in [Input::default(), confirm.clone(), Input::default()] {
                g.update(STEP, &i, &mut audio);
                (0..20).for_each(|_| { g.update(STEP, &Input::default(), &mut audio); });
            }
        };
        for start in ["a new start", "the title"] {
            assert_eq!(g.ui.screen, Screen::Title);
            choose_first(&mut g);
            assert_eq!((g.ui.screen, g.checkpoint, g.player.gems, g.player.secrets, g.player.medkits), (Screen::Play, 4, 7, 1, 2), "from {start}");
            assert!(g.player.pos.distance(g.world.checkpoints[4].pos) < 1.0, "from {start}: {}", g.player.pos);
            assert_eq!(g.world.taken(), taken);
            g.ui_action(UiAction::QuitToTitle, &mut Audio::new(None), &mut vec![]);
        }
        assert_eq!(g.ui.saved_run().map(|r| r.checkpoint), Some(4));
    }
    #[test]
    fn the_last_sun_is_saved_before_leaving_a_revisit() {
        let Ok(gpu) = Gpu::new(None, (64, 64)) else { return eprintln!("no GPU: skipped") };
        let mut r = Renderer::new(&gpu, Quality::Low);
        let mut g = Game::new(&gpu, &mut r, Chapter::Prologue);
        let (mut audio, mut req) = (Audio::new(None), vec![]);
        let level = crate::world::level::build(Chapter::Prologue);
        let suns: Vec<_> = level.items.iter().enumerate().filter(|(_, i)| i.kind == Pickup::Secret).collect();
        let remaining = suns[0].1.pos - Vec3::Y * 0.7;
        let ids: Vec<_> = suns.iter().map(|(id, _)| *id as u32).collect();
        assert_eq!(ids.len(), 5);
        g.arrive(Trip::NewGame);
        g.warp(10);
        g.world.set_taken(&ids[1..]);
        g.player.secrets = 4;
        g.stats.seconds = 234.0;
        let relic = g.world.usables.iter().find(|u| u.kind == crate::world::UseKind::Relic && u.enabled).unwrap().id;
        let mut ev = vec![];
        g.world.use_item(relic, &mut ev);
        g.dispatch(ev, &mut audio, &mut req);
        assert_eq!(g.ui.screen, Screen::Levels);
        let revisit = UiAction::Play { chapter: Chapter::Prologue, fresh: true };
        for attempt in 0..2 {
            g.ui_action(revisit, &mut audio, &mut req);
            assert_eq!(g.ui.screen, Screen::Play);
            assert_eq!(g.checkpoint, 0);
            assert_eq!(g.world.objective, "");
            assert!(g.world.usables.iter().any(|u| u.kind == crate::world::UseKind::Relic && u.enabled));
            assert!(!g.world.fights(true).is_empty());
            let mut ev = vec![];
            g.world.update(STEP, &mut g.ph, remaining, 0, &mut ev);
            let found = ev.iter().filter(|e| matches!(e, Event::Pickup(Pickup::Secret))).count();
            assert_eq!(found, 1 - attempt);
            g.dispatch(ev, &mut audio, &mut req);
            let saved = g.ui.saved_run().unwrap().clone();
            assert_eq!(saved.secrets, 5);
            assert!(ids.iter().all(|id| saved.taken.contains(id)));
            g.resume(&saved);
            req.clear();
            g.ui_action(UiAction::ReturnMap, &mut audio, &mut req);
            assert_eq!(req, [Request::Travel(Chapter::Home)]);
            assert_eq!(g.trip.take(), Some(Trip::Home));
            assert!(g.ui.settings().passport.on_map);
            assert_eq!(g.ui.settings().passport.entries[&Chapter::Prologue].best, Some(234.0));
        }
    }

    /// Everything in a level can be done again without a new game. Only what she has collected of her mother's suns stays collected.
    #[test]
    fn a_level_starts_over_from_the_pause_menu() {
        use crate::world::level::build::Flag;
        let Ok(gpu) = Gpu::new(None, (64, 64)) else { return eprintln!("no GPU: skipped") };
        let mut r = Renderer::new(&gpu, Quality::Low);
        let mut audio = Audio::new(None);
        let mut req = vec![];
        let mut g = Game::new(&gpu, &mut r, Chapter::Orrery);
        g.ui.return_to_map(Run::default(), true);
        g.arrive(Trip::Expedition { run: Box::new(Run { chapter: Chapter::Orrery, ..Default::default() }), fresh: true });
        let clean = g.progress(None);
        let sun = crate::ui::expeditions::sun_ids(Chapter::Orrery)[0];
        g.world.restore_deeds(5, &[Flag::SimurghFallen, Flag::RoseWon, Flag::Astrolabe], &mut g.ph);
        g.world.set_taken(&[sun, 2]);
        g.enemies.defeated = 3;
        g.player.secrets = 1;
        g.stats.seconds = 99.0;
        g.warp(5);
        g.ui_action(UiAction::StartOver, &mut audio, &mut req);
        assert!(req.is_empty() && g.ui.screen == Screen::Play);
        let now = g.progress(None);
        assert_eq!((now.checkpoint, now.defeated, now.secrets, now.stats.seconds), (0, 0, 1, 0.0));
        assert_eq!((&now.deeds, &now.taken, &now.pocket), (&clean.deeds, &vec![sun], &clean.pocket));
        assert!(now.anew && g.ui.settings().passport.cleared(Chapter::Prologue));
    }

    /// A clear commits the map and waits for a choice. Returning preserves the local runs.
    #[test]
    fn the_story_returns_to_the_atlas() {
        let Ok(gpu) = Gpu::new(None, (64, 64)) else { return eprintln!("no GPU: skipped") };
        let mut r = Renderer::new(&gpu, Quality::Low);
        let mut audio = Audio::new(None);
        let mut a = Game::new(&gpu, &mut r, Chapter::Prologue);
        a.arrive(Trip::NewGame);
        let mut req = vec![];
        let visit = |chapter| UiAction::Play { chapter, fresh: true };
        a.ui_action(visit(Chapter::Harbour), &mut audio, &mut req);
        assert!(req.is_empty());
        (a.player.gems, a.player.medkits, a.player.secrets) = (9, 2, 3);
        a.stats.seconds = 95.0;
        a.dispatch(vec![Event::RelicTaken], &mut audio, &mut req);
        assert!(req.is_empty() && a.ui.screen == Screen::Levels);
        assert_eq!(a.ui.settings().passport.entries[&Chapter::Prologue].best, Some(95.0));
        let before = a.ui.settings().clone();
        for _ in 0..20 { a.update(STEP, &Input::default(), &mut audio); }
        assert_eq!(a.stats.seconds, 95.0);
        a.ui_action(visit(Chapter::Court), &mut audio, &mut req);
        assert_eq!(req, [Request::Travel(Chapter::Court)]);
        assert_eq!(a.ui.settings(), &before, "no commit until arrival");
        let mut b = Game::new(&gpu, &mut r, Chapter::Court);
        std::mem::swap(&mut a.ui, &mut b.ui);
        b.ui.chapter = Chapter::Court;
        b.arrive(a.trip.take().expect("a trip"));
        assert_eq!(b.ui.run_of(Chapter::Prologue).unwrap().secrets, 3);
        assert_eq!((b.ui.screen, b.checkpoint, b.player.gems, b.player.medkits, b.player.secrets), (Screen::Play, 0, 9, 2, 0));
        (0..30).for_each(|_| drop(b.update(STEP, &Input::default(), &mut audio)));
        assert!(b.player.pos.distance(b.world.checkpoints[0].pos) < 1.0);

        // Two of the suns shine, then she falls, and then the game is closed.
        use crate::world::level::build::Flag::{ClockSun, HighSun, RootsOpen, TilesSun};
        b.world.restore_deeds(3, &[TilesSun, HighSun], &mut b.ph);
        b.checkpoint = 3;
        b.ui_action(UiAction::RestartCheckpoint, &mut audio, &mut vec![]);
        let has = |g: &Game| [TilesSun, HighSun, ClockSun, RootsOpen].map(|f| g.world.deeds().contains(&f));
        assert_eq!(has(&b), [true, true, false, false]);
        assert!(b.player.pos.distance(b.world.checkpoints[3].pos) < 1.0);
        b.leave(None);
        let run = b.ui.saved_run().cloned();
        for chapter in [Chapter::Court, Chapter::Prologue] {
            let mut c = Game::new(&gpu, &mut r, chapter);
            c.ui.set_run(run.clone());
            let mut req = vec![];
            c.ui_action(UiAction::Continue, &mut audio, &mut req);
            if chapter == Chapter::Prologue {
                assert!(matches!(req[..], [Request::Travel(Chapter::Court)]));
                let trip = c.trip.take().expect("a trip");
                c = Game::new(&gpu, &mut r, Chapter::Court);
                c.ui.set_run(run.clone());
                c.arrive(trip);
            }
            assert_eq!((has(&c), c.checkpoint, c.player.gems), ([true, true, false, false], 3, 9));
        }
        b.ui_action(UiAction::NewGame, &mut audio, &mut req);
        assert!(matches!(req[..], [_, Request::Travel(Chapter::Prologue)]) && b.trip == Some(Trip::NewGame));
    }
    use crate::{input::{InputState, tests::{finger, slide}}, ui::touch::{self, ATTACK, CONTEXT, DODGE, JUMP, PAUSE}};

    /// A phone: fingers go in like on the real one and the game answers with its situation, as in the main loop.
    struct Phone { gpu: Gpu, r: Renderer, g: Game, input: InputState, audio: Audio, frame: Frame, dt: f32 }
    /// What the helpers of the input tests take for the window.
    const WINDOW: (u32, u32) = (1600, 720);
    const THUMB: Vec2 = vec2(230.0, 520.0);

    impl Phone {
        fn new(size: (u32, u32), q: Quality) -> Option<Self> {
            Self::in_chapter(size, q, Default::default())
        }
        fn in_chapter(size: (u32, u32), q: Quality, chapter: Chapter) -> Option<Self> {
            let gpu = Gpu::new(None, size).ok()?;
            let mut r = Renderer::new(&gpu, q);
            let mut g = Game::new(&gpu, &mut r, chapter);
            g.ui.screen = Screen::Play;
            Some(Self { gpu, r, g, input: InputState::default(), audio: Audio::new(None), frame: Frame::default(), dt: STEP + 1e-6 })
        }
        fn run(&mut self, frames: u32) {
            for _ in 0..frames {
                let i = self.input.poll(self.dt, self.g.ui.screen == Screen::Play);
                self.g.update(self.dt, &i, &mut self.audio);
                self.input.situation = self.g.situation();
                self.frame = self.g.frame(self.gpu.size, &self.input.touch(), i.device);
            }
        }
        fn start(&mut self, checkpoint: u32) {
            self.g.ui.screen = Screen::Play;
            self.g.warp(checkpoint);
            self.walk(Vec2::ZERO);
            self.run(30);
        }
        fn place(&mut self, at: Vec3, yaw: f32) {
            self.g.player.respawn(at, yaw);
            self.g.cam.snap(at, yaw);
            self.run(20);
        }
        fn slide(&mut self, id: u64, to: Vec2) { self.input.event(&slide(id, to), WINDOW) }
        /// The nearest enemy, once the guardians of the clearing are awake.
        fn fight(&mut self) -> Target {
            self.start(3);
            self.walk(Vec2::Y);
            assert!(self.until(600, |p| p.g.enemies.in_combat()), "no fight at {}", self.g.player.pos);
            self.walk(Vec2::ZERO);
            assert!(self.until(300, |p| p.g.enemies.targets().len() > 1 && p.shows(ATTACK) && p.shows(DODGE)));
            let away = |t: &Target| t.pos.distance(self.g.player.pos);
            self.g.enemies.targets().into_iter().min_by(|a, b| away(a).total_cmp(&away(b))).expect("an enemy")
        }
        fn down(&mut self, id: u64, at: Vec2) { self.input.event(&finger(id, at, true), WINDOW) }
        fn up(&mut self, id: u64) { self.input.event(&finger(id, Vec2::ZERO, false), WINDOW) }
        /// Pushes the left thumb, x right and y forward; zero lifts it.
        fn walk(&mut self, dir: Vec2) {
            self.up(1);
            if dir != Vec2::ZERO {
                self.down(1, THUMB);
                self.slide(1, THUMB + dir * vec2(78.0, -78.0));
            }
        }
        fn at(slot: usize) -> Vec2 { touch::center(&touch::MINIMAL[slot], 1600.0) }
        fn tap(&mut self, slot: usize) {
            self.down(2, Self::at(slot));
            self.run(3);
            self.up(2);
            self.run(1);
        }
        fn shows(&self, slot: usize) -> bool { self.input.touch().buttons[slot].now.is_some() }
        fn until(&mut self, frames: u32, done: impl Fn(&Self) -> bool) -> bool {
            (0..frames).any(|_| { self.run(1); done(self) })
        }
        fn state(&self) -> MoveState { self.g.player.state }
        fn save(&mut self, name: &str) {
            let Some(out) = std::env::var_os("THUMBS_OUT") else { return };
            let tex = self.gpu.offscreen();
            self.r.render(&self.gpu, &tex.create_view(&Default::default()), &self.frame);
            self.gpu.save_png(&tex, &std::path::Path::new(&out).join(format!("{name}_{}.png", self.gpu.size.0))).expect("a writable folder");
        }
    }

    #[test]
    fn two_thumbs_can_dive_and_ring_the_drowned_bell() {
        use crate::world::level::build::Flag;
        let Some(mut p) = Phone::in_chapter(WINDOW, Quality::Lowest, Chapter::Harbour) else { return eprintln!("no GPU: skipped") };
        p.start(5);
        // The belfry has opened the sluice. The clapper is still submerged.
        p.g.world.restore_deeds(5, &[Flag::BoatDocked, Flag::TowerChain, Flag::SluiceOpen], &mut p.g.ph);
        assert!(!p.g.world.achieved(Flag::StoreChain));
        p.down(9, vec2(800., 200.));
        p.up(9);
        p.place(vec3(0., -1.59, 91.), 0.);
        assert!(p.state() == MoveState::Swim && p.shows(DODGE) && p.shows(JUMP));
        for (leg, end) in [(1, 99.), (2, 110.)] {
            p.down(2, Phone::at(DODGE));
            p.walk(Vec2::Y);
            assert!(p.until(300, |p| p.g.player.pos.z >= end), "leg {leg} stopped at {}", p.g.player.pos);
            p.walk(Vec2::ZERO);
            assert!(p.g.player.pos.y < -3. && p.g.player.air < 1.);
            if leg == 1 {
                p.up(2);
                p.run(145);
                assert_eq!(p.g.player.air, 1.);
                p.save("chapel");
            } else {
                p.run(20);
                assert!(p.shows(CONTEXT));
                p.save("clapper");
                p.up(2);
                p.tap(CONTEXT);
                assert!(p.g.world.achieved(Flag::StoreChain));
            }
        }
    }

    #[test]
    fn two_thumbs_play_the_game() {
        let Some(mut p) = Phone::new((156, 72), Quality::Low) else { return eprintln!("no GPU: skipped") };
        let from = p.g.player.pos;
        p.down(9, vec2(800.0, 200.0));
        p.up(9);
        p.run(30);
        let on = |p: &Phone| (0..touch::MINIMAL.len()).filter(|&i| p.shows(i)).collect::<Vec<_>>();
        assert_eq!(on(&p), [JUMP, PAUSE], "a calm start");
        p.walk(Vec2::Y);
        p.run(60);
        assert!(p.g.player.pos.z > from.z + 2.0, "{}", p.g.player.pos);
        p.tap(JUMP);
        assert_eq!(p.state(), MoveState::Jump);
        p.walk(Vec2::ZERO);
        p.down(2, Phone::at(PAUSE));
        p.run(2);
        p.up(2);
        assert_eq!(p.g.ui.screen, Screen::Pause);
        p.g.ui.screen = Screen::Play;
        p.run(60);

        // The guardians of the clearing bring the fight buttons, and firing with the thumb locks on.
        p.fight();
        p.down(2, Phone::at(ATTACK));
        assert!(p.until(90, |p| p.g.combat.locked.is_some() && p.g.stats.shots > 0));
        p.up(2);
        p.tap(DODGE);
        assert_eq!(p.state(), MoveState::Dodge);
        assert!(p.g.combat.locked.is_some(), "the lock outlasts the shot");
    }

    #[test]
    fn high_grass_offers_to_hide_her() {
        let Some(mut p) = Phone::new((156, 72), Quality::Low) else { return eprintln!("no GPU: skipped") };
        p.start(0);
        p.g.notice_grass(&[Event::Sfx(Sfx::Rustle, p.g.player.pos + vec3(0.5, 0.0, 0.5))]);
        assert!(p.g.grass.is_none(), "a rabbit");
        // Right through a patch, and back into the middle of it.
        p.place(vec3(-6.0, 0.1, 3.4), 0.0);
        p.walk(Vec2::Y);
        assert!(p.until(120, |p| p.shows(CONTEXT)), "nothing at {}", p.g.player.pos);
        p.run(15);
        p.walk(Vec2::ZERO);
        p.run(15);
        p.tap(CONTEXT);
        p.run(40);
        assert!(p.g.player.crouching && p.g.anim.crouching && p.g.world.cover() > 0.5, "{}", p.g.player.pos);
        assert!(p.shows(CONTEXT));
        // Out of the grass there is nothing to hide in.
        p.walk(Vec2::Y);
        assert!(p.until(300, |p| !p.g.player.crouching), "{}", p.g.player.pos);
        assert!(p.g.player.pos.z < 11.0, "{}", p.g.player.pos);
        p.start(0);
        assert!(!p.shows(CONTEXT));
    }

    #[test]
    fn a_camera_drag_never_drops_her() {
        let Some(mut p) = Phone::new((156, 72), Quality::Low) else { return eprintln!("no GPU: skipped") };
        p.down(9, vec2(800.0, 200.0));
        p.up(9);
        p.start(0);
        p.place(vec3(2.4, 0.9, 47.0), 0.0);
        p.walk(Vec2::Y);
        p.run(14);
        p.tap(JUMP);
        assert!(p.until(90, |p| p.state() == MoveState::LedgeHang), "{:?} at {}", p.state(), p.g.player.pos);
        p.walk(Vec2::ZERO);
        p.run(20);
        assert!(p.shows(DODGE));
        let (yaw, hold) = (p.g.cam.yaw, p.g.player.pos);
        p.down(2, Phone::at(DODGE));
        for n in 1..20 {
            p.slide(2, Phone::at(DODGE) - vec2(n as f32 * 6.0, 0.0));
            p.run(1);
        }
        p.up(2);
        p.run(30);
        assert!(p.state() == MoveState::LedgeHang && p.g.player.pos.distance(hold) < 0.05);
        assert!((p.g.cam.yaw - yaw).abs() > 0.3, "it turned the view");
        p.tap(DODGE);
        assert!(p.until(60, |p| p.g.player.on_ground()));
    }

    #[test]
    fn two_thumbs_sprint_slide_guard_and_strike() {
        let Some(mut p) = Phone::new((156, 72), Quality::Low) else { return eprintln!("no GPU: skipped") };
        p.down(9, vec2(800.0, 200.0));
        p.up(9);
        p.start(0);
        p.walk(Vec2::Y * 1.55);
        p.run(35);
        assert!(p.g.player.agility.sprinting && p.shows(touch::SWEEP));
        p.tap(touch::SWEEP);
        assert_eq!(p.state(), MoveState::Slide);
        p.run(7);
        p.tap(JUMP);
        assert_eq!(p.state(), MoveState::Jump);
        p.fight();
        assert!(p.shows(touch::GUARD) && p.shows(touch::SWEEP));
        p.tap(touch::GUARD);
        assert_eq!(p.state(), MoveState::Guard);
        p.run(16);
        p.tap(JUMP);
        p.tap(ATTACK);
        assert_eq!(p.state(), MoveState::AirKick);
        assert!(!p.g.combat.fired);
    }

    /// Two physics steps per touch poll at 30 Hz, and one every other poll at 120.
    /// A quick press must be saved until the step, then consumed exactly once.
    #[test]
    fn touch_parry_and_sweep_link_up_at_both_frame_rates() {
        let Some(mut p) = Phone::new((156, 72), Quality::Low) else { return eprintln!("no GPU: skipped") };
        for hz in [30, 120] {
            p.dt = 1.0 / hz as f32;
            p.g.warp(3);
            p.input = InputState::default();
            p.input.situation = p.g.situation();
            p.input.poll(p.dt, true);
            let (mut parried, mut swept, mut chain) = (false, false, 0);
            // Times in sixtieths of a second: first the way there, then the right thumb does what the fight asks for.
            let frame = |tick: u32| tick * hz / 60;
            let (mut lift, mut next) = (0, 0);
            for n in 0..frame(1800) {
                for (at, dir) in [(0, Vec2::Y), (42, Vec2::Y * 1.55), (108, Vec2::Y), (151, Vec2::ZERO)] {
                    if n == frame(at) { p.walk(dir) }
                }
                if n == lift { p.up(2) }
                let due = p.g.enemies.incoming(&p.g.ph).is_some_and(|(_, left)| left < 0.11);
                let tap = if due && n > lift { Some(touch::GUARD) } else if !parried || n < next {
                    None
                } else if p.g.combat.chain >= 3 && !swept { Some(touch::SWEEP) } else { Some(ATTACK) };
                if let Some(action) = tap {
                    p.up(2);
                    p.down(2, Phone::at(action));
                    (lift, next) = (n + frame(4), n + frame(if action == touch::SWEEP { 20 } else { 15 }));
                }
                p.run(1);
                parried |= p.g.combat.counter > 0.0;
                swept |= p.state() == MoveState::Slide;
                chain = chain.max(p.g.combat.chain);
                assert!(!p.g.combat.fired, "unexpected shot at {hz} Hz on frame {n}");
                if parried && swept && !p.g.enemies.in_combat() { break }
            }
            p.up(2);
            assert!(parried && swept && chain >= 9, "{hz} Hz, parry {parried}, sweep {swept}, chain {chain}");
            assert!(p.g.player.hp > 0.8, "{hz} Hz: {}", p.g.player.hp);
        }
    }

    #[test]
    fn a_kick_after_a_shot_keeps_the_focus() {
        let Some(mut p) = Phone::new((156, 72), Quality::Low) else { return eprintln!("no GPU: skipped") };
        let t = p.fight();
        let side = (p.g.player.pos - t.pos).with_y(0.0).normalize();
        p.place(t.pos.with_y(p.g.player.pos.y) + side * (t.radius + 1.0), dir_yaw(-side));
        p.g.player.hp = 1.0;
        p.g.combat.focus = 1.0;
        p.down(2, Phone::at(ATTACK));
        p.run(20);
        p.up(2);
        p.run(6);
        assert!(p.g.combat.near, "{:?}", p.state());
        p.tap(ATTACK);
        assert_eq!((p.state(), p.g.combat.focus), (MoveState::Melee, 1.0));
    }

    #[test]
    fn holding_the_button_moves_a_block() {
        let Some(mut p) = Phone::new((156, 72), Quality::Low) else { return eprintln!("no GPU: skipped") };
        p.start(5);
        let b = p.g.world.blocks[0];
        p.place(b.pos - vec3(0.0, b.half.y - 0.05, b.half.z + 0.5), 0.0);
        assert!(p.shows(CONTEXT));
        p.down(2, Phone::at(CONTEXT));
        p.walk(Vec2::Y);
        p.run(120);
        let moved = p.g.world.blocks[0].pos.distance(b.pos);
        assert!(p.state() == MoveState::Push && moved > 1.0, "{:?} {moved}", p.state());
    }

    /// Above 60 Hz many frames run no step; what the thumb did in them counts all the same.
    #[test]
    fn a_swipe_changes_the_target_at_every_frame_rate() {
        let Some(mut p) = Phone::new((156, 72), Quality::Low) else { return eprintln!("no GPU: skipped") };
        for hz in [60, 90, 120] {
            p.dt = STEP + 1e-6;
            p.fight();
            p.down(2, Phone::at(ATTACK));
            assert!(p.until(90, |p| p.g.combat.locked.is_some()));
            p.dt = 1.0 / hz as f32;
            let first = p.g.combat.locked;
            // The other one may stand on either side.
            let changed = [1.0, -1.0].into_iter().any(|side| {
                let frames = hz / 10;
                for n in 1..=frames {
                    p.slide(2, Phone::at(ATTACK) + vec2(side * 65.0 * n as f32 / frames as f32, 0.0));
                    p.run(1);
                }
                let changed = p.g.combat.locked != first;
                p.slide(2, Phone::at(ATTACK));
                p.run(hz / 2);
                changed
            });
            p.up(2);
            assert!(changed, "at {hz} Hz");
        }
    }

    /// Pictures of the game as it looks on a phone: `THUMBS_OUT=dir cargo test --lib thumbs_gallery -- --ignored`, in Spanish with `THUMBS_LANG=es`.
    #[test]
    #[ignore = "writes images for a person to look at"]
    fn thumbs_gallery() {
        if let Some(l) = std::env::var("THUMBS_LANG").ok().and_then(|l| crate::i18n::Lang::from_code(&l)) { crate::i18n::set(l) }
        for size in [(1560, 720), (960, 720)] {
            let mut p = Phone::new(size, Quality::Medium).expect("a GPU");
            p.down(9, vec2(800.0, 200.0));
            p.up(9);
            p.start(0);
            p.save("first_time");
            p.walk(Vec2::Y * 1.55);
            p.run(39);
            p.save("sprint");
            p.tap(touch::SWEEP);
            p.run(10);
            p.save("slide");
            p.fight();
            p.run(18);
            p.tap(touch::GUARD);
            p.run(4);
            p.save("guard");
            p.run(12);
            p.tap(JUMP);
            p.tap(ATTACK);
            p.run(9);
            p.save("air_kick");
            p.start(0);
            p.walk(Vec2::Y);
            p.run(80);
            let block = p.g.world.blocks[0].pos - vec3(0.0, p.g.world.blocks[0].half.y - 0.05, p.g.world.blocks[0].half.z + 1.2);
            // Where she starts, and when she jumps.
            for (name, checkpoint, from, jumps) in [
                ("cliff", 0, vec3(0.0, 0.1, 10.0), &[][..]),
                ("ledge", 0, vec3(2.4, 0.9, 47.0), &[14]),
                ("ring", 2, vec3(2.0, 15.3, 110.0), &[25]),
                ("vines", 1, vec3(9.4, 8.5, 97.0), &[]),
                ("pole", 2, vec3(2.0, 15.3, 129.5), &[12]),
                ("clearing", 3, vec3(0.0, 18.1, 158.0), &[]),
                ("puzzle", 5, block, &[]),
                ("shaft", 8, Vec3::ZERO, &[]),
                ("arena", 9, Vec3::ZERO, &[]),
            ] {
                p.start(checkpoint);
                if from != Vec3::ZERO { p.place(from, 0.0) }
                p.walk(Vec2::Y);
                let (mut last, mut shots) = (vec![], 0);
                for n in 0..420 {
                    if jumps.contains(&n) { p.down(2, Phone::at(JUMP)) }
                    p.run(1);
                    if jumps.contains(&(n - 6)) { p.up(2) }
                    if name == "ring" && n == 48 { p.down(3, Phone::at(CONTEXT)) }
                    if name == "ring" && n == 60 { p.up(3) }
                    if name == "puzzle" && n == 60 { p.walk(Vec2::ZERO); p.tap(CONTEXT) }
                    // One picture for each new set of buttons, once it has faded in.
                    let slots = p.input.touch().buttons;
                    let on: Vec<_> = slots.iter().map(|i| i.now.map(|n| n.want.icon)).collect();
                    if on != last && shots < 5 && slots.iter().filter_map(|b| b.now).all(|n| n.age > 0.3) {
                        p.save(&format!("{name}_{n:03}_{:?}", p.state()));
                        (last, shots) = (on, shots + 1);
                    }
                }
            }
        }
    }
}
