//! Ties the systems together: fixed 60 Hz step, event dispatch and `Frame` assembly.
use crate::{anim::Animator, audio::{Audio, Surroundings}, camera::CameraRig, character::Kaia, combat::Combat, enemies::Enemies, gpu::Gpu, input::TouchView, mood::{Facts, NEAR, Reader},
    player::Player, render::{Quality, Renderer}, types::*, ui::{Hud, Run, Screen, Ui, UiAction}, voice::Voice, world::{World, physics::Physics}};

pub const STEP: f32 = 1.0 / 60.0;

/// Changes the platform layer has to apply.
#[derive(Clone, Copy, Debug, PartialEq)] pub enum Request { Exit, Quality(Quality), Rumble(f32, f32) }

pub struct Game {
    pub world: World, pub ph: Physics, pub player: Player, pub cam: CameraRig, pub enemies: Enemies, pub combat: Combat, pub kaia: Kaia,
    pub anim: Animator, pub ui: Ui, pub checkpoint: u32, pub particles: crate::particles::Particles,
    time: f32, acc: f32, slowmo: f32, hurt: f32, fade: f32, dead_t: f32, fps: f32, mood: Reader, voice: Voice, stats: Stats, /// Input that waits for the next fixed step: above 60 Hz many frames run none.
    pending: Input,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)] #[serde(default)] pub struct Stats { pub shots: u32, pub hits: u32, pub kills: u32, pub deaths: u32, pub seconds: f32 }

impl Game {
    pub fn new(gpu: &Gpu, r: &mut Renderer) -> Self {
        let mut ph = Physics::new();
        let world = World::new(gpu, r, &mut ph);
        ph.step(STEP);
        let c = world.checkpoints[0];
        Self { enemies: Enemies::new(gpu, r), combat: Combat::new(gpu, r), kaia: Kaia::new(gpu, r), ui: Ui::new(gpu, r), anim: Animator::new(),
            player: Player::new(c.pos, c.yaw), cam: CameraRig::new(c.yaw), world, ph, checkpoint: 0, particles: Default::default(),
            time: 0.0, acc: 0.0, slowmo: 0.0, hurt: 0.0, fade: 1.0, dead_t: 0.0, fps: 60.0, mood: Reader::default(), voice: Voice::default(), stats: Stats::default(), pending: Input::default() }
    }

    /// Jumps to a checkpoint with a consistent world (also used by tests).
    pub fn warp(&mut self, id: u32) {
        let c = self.world.checkpoints.iter().copied().find(|c| c.id == id).unwrap_or(self.world.checkpoints[0]);
        self.checkpoint = c.id;
        self.world.restore(c.id, &mut self.ph);
        self.enemies.reset(c.id);
        self.ph.step(STEP);
        self.player.respawn(c.pos, c.yaw);
        self.combat.aim = None; self.combat.locked = None;
        self.cam.snap(c.pos, c.yaw);
        self.kaia.reset_physics();
        self.dead_t = 0.0; self.slowmo = 0.0; self.fade = 1.0;
    }

    pub fn new_game(&mut self) {
        let c = self.world.checkpoints[0];
        self.player = Player::new(c.pos, c.yaw);
        self.stats = Stats::default();
        self.world.renew();
        self.warp(c.id);
    }
    pub fn stats(&self) -> Stats { self.stats }

    fn progress(&self, left: Option<u64>) -> Run {
        let p = &self.player;
        Run { checkpoint: self.checkpoint, gems: p.gems, secrets: p.secrets, medkits: p.medkits, taken: self.world.taken(), stats: self.stats, left }
    }
    fn resume(&mut self, run: &Run) {
        self.warp(run.checkpoint);
        self.world.set_taken(&run.taken);
        (self.player.gems, self.player.secrets, self.player.medkits) = (run.gems, run.secrets, run.medkits.max(1));
        self.stats = run.stats;
    }

    /// Pauses and saves. `at`: the player went to another app and may come back; `None`: the game closes.
    pub fn leave(&mut self, at: Option<u64>) {
        if self.ui.in_game() { self.ui.set_run(Some(self.progress(at))) }
        else if let Some(run) = self.ui.saved_run().cloned() { self.ui.set_run(Some(Run { left: None, ..run })) }
        if self.ui.screen == Screen::Play { self.ui.screen = Screen::Pause }
    }
    /// Android ends waiting apps when it needs their memory. After a short absence the player finds the game as it was, not the title.
    pub fn reopen(&mut self, now: u64) {
        const SHORT: u64 = 60 * 60;
        let Some(run) = self.ui.saved_run().filter(|r| r.left.is_some_and(|t| now.saturating_sub(t) < SHORT)).cloned() else { return };
        self.resume(&run);
        self.ui.screen = Screen::Pause;
    }

    /// Real frame `dt`. Edge-triggered input is consumed by the first fixed step.
    pub fn update(&mut self, dt: f32, i: &Input, audio: &mut Audio) -> Vec<Request> {
        let mut req = vec![];
        let mut ev = vec![];
        let dt = dt.clamp(0.0, 0.1);
        self.fps += (1.0 / dt.max(1e-3) - self.fps) * 0.05;
        if self.ui.screen == Screen::Play && i.pause.pressed { self.ui.screen = Screen::Pause; ev.push(Event::Sfx(Sfx::UiAccept, self.player.pos)); }
        else { for a in self.ui.update(dt, i, &mut ev) { self.ui_action(a, audio, &mut req) } }

        let live = matches!(self.ui.screen, Screen::Play | Screen::Title | Screen::Ending | Screen::Dead) || self.ui.live_backdrop();
        if live {
            let scale = if self.slowmo > 0.0 { 0.35 } else { 1.0 };
            self.slowmo = (self.slowmo - dt).max(0.0);
            self.acc += dt * scale;
            let mut inp = if self.ui.screen == Screen::Play { i.clone() } else { Input::default() };
            if self.ui.screen == Screen::Play { inp.carry(&self.pending) }
            // The first step sees the whole turn of the frame, to tell a flick from slow aiming; the camera applies it once.
            let look = inp.look * self.cam.sensitivity;
            inp.look = look;
            while self.acc >= STEP {
                self.acc -= STEP;
                self.step(&inp, &mut ev);
                inp.consume();
                inp.look = Vec2::ZERO;
            }
            inp.look = Vec2::ZERO;
            self.pending = inp.clone();
            inp.look = look;
            let lock = self.combat.locked.and_then(|id| self.enemies.targets().into_iter().find(|t| t.id == id)).map(|t| t.pos);
            self.cam.update(dt, &inp, &self.player, lock, &self.world, &self.ph);
            // The title and the pages opened from it look around slowly.
            if !matches!(self.ui.screen, Screen::Play | Screen::Ending | Screen::Dead) { self.cam.yaw += dt * 0.05 }
        }
        if live { self.voice.update(dt) }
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
            UiAction::NewGame => { self.new_game(); self.ui.screen = Screen::Play }
            UiAction::Resume => self.ui.screen = Screen::Play,
            // From the title screen this is "Continue".
            UiAction::RestartCheckpoint => {
                match self.ui.saved_run().cloned() { Some(run) if self.ui.screen == Screen::Title => self.resume(&run), _ => self.warp(self.checkpoint) }
                self.ui.screen = Screen::Play
            }
            UiAction::QuitToTitle => { self.leave(None); self.new_game(); self.ui.screen = Screen::Title }
            UiAction::Exit => req.push(Request::Exit),
            UiAction::Quality(q) => req.push(Request::Quality(q)),
            UiAction::Volume { music, sfx } => audio.volumes(music, sfx),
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
            title: self.ui.screen == Screen::Title,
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

    /// One fixed simulation step.
    fn step(&mut self, i: &Input, ev: &mut Vec<Event>) {
        self.time += STEP;
        self.stats.seconds += STEP;
        self.world.guest = Presence { pos: self.player.pos, vel: self.player.vel, crouching: self.player.crouching };
        self.world.update(STEP, &mut self.ph, self.player.pos, self.enemies.alive(), ev);
        self.ph.step(STEP);
        self.combat.update(STEP, i, &mut self.player, &self.cam.cam, &mut self.enemies, &self.ph, ev);
        self.player.update(STEP, i, self.cam.yaw, self.combat.aim, &mut self.world, &mut self.ph, ev);
        self.enemies.update(STEP, self.player.pos, &self.world, &self.ph, ev);
        self.world.hear(ev);
        let (pos, rot) = (self.player.pos, self.player.rot());
        self.anim.set_talking(self.ui.talking());
        self.anim.crouching = self.player.crouching;
        self.anim.update(STEP, pos, rot, &self.player.anim);
        self.player.animated_footsteps(&self.anim.footsteps, ev);
        self.kaia.look_at(self.player.anim.look_at);
        self.kaia.update(STEP, pos, rot, &self.anim.pose, &self.anim.face, self.world.wind);
        self.particles.update(STEP);
        for e in ev.iter() { match e { Event::Burst(b, p, d) => self.particles.burst(*b, *p, *d), Event::HurtPlayer { .. } => {} _ => {} } }
        // Damage resolves inside the step so dodge and hit share the same instant.
        let hits: Vec<_> = ev.iter().filter_map(|e| if let Event::HurtPlayer { amount, from } = e { Some((*amount, *from)) } else { None }).collect();
        ev.retain(|e| !matches!(e, Event::HurtPlayer { .. } | Event::Burst(..)));
        for (a, f) in hits {
            let before = self.player.hp;
            self.player.hurt(a, f, ev);
            if self.player.hp < before { self.hurt = 1.0 }
        }
    }

    fn dispatch(&mut self, ev: Vec<Event>, audio: &mut Audio, req: &mut Vec<Request>) {
        for e in ev { match e {
            Event::Sfx(s, p) => { match s { Sfx::Shot => self.stats.shots += 1, Sfx::ShotHit => self.stats.hits += 1, _ => {} }
                audio.play(s, p);
                if let Some(l) = self.voice.react(s, p, self.player.pos) { audio.say(l, self.player.chest()) }
            }
            Event::Shake(a) => self.cam.shake(a),
            Event::Rumble(s, t) => req.push(Request::Rumble(s, t)),
            Event::EnemyDied(_) => self.stats.kills += 1,
            Event::Checkpoint(id) => { self.checkpoint = id; self.ui.set_run(Some(self.progress(None))) }
            Event::Say(l) => self.ui.say(l),
            Event::Hint(l) => self.ui.hint(l),
            Event::Pickup(p) => match p { Pickup::Gem => self.player.gems += 1, Pickup::Medkit => self.player.medkits = (self.player.medkits + 1).min(5), Pickup::Secret => self.player.secrets += 1 },
            Event::SlowMo(t) => self.slowmo = self.slowmo.max(t),
            Event::RelicTaken => { self.ui.stats = Some(self.stats); self.ui.screen = Screen::Ending }
            Event::Trigger(_) | Event::HitEnemy { .. } | Event::HurtPlayer { .. } | Event::Burst(..) => {}
        } }
    }

    pub fn frame(&mut self, size: (u32, u32), touch: &TouchView, device: Device) -> Frame {
        let mut f = Frame { time: self.time, camera: self.cam.cam, env: self.world.env, hurt: self.hurt, fade: self.fade, player_pos: self.player.pos,
            slowmo: if self.slowmo > 0.0 { 1.0 } else { 0.0 }, ..Default::default() };
        self.world.draw(&mut f);
        self.enemies.draw(&mut f);
        self.combat.draw(&self.kaia, &self.player, &mut f);
        f.skinned.push(self.kaia.draw((self.hurt - 0.75).max(0.0) * 1.4));
        self.particles.draw(&mut f);
        let aspect = size.0 as f32 / size.1.max(1) as f32;
        let lock = self.combat.locked.and_then(|id| self.enemies.targets().into_iter().find(|t| t.id == id))
            .and_then(|t| project(&self.cam.cam, aspect, t.pos).map(|p| (p, t.hp)));
        let hud = Hud { hp: self.player.hp, medkits: self.player.medkits, gems: self.player.gems, secrets: self.player.secrets, focus: self.combat.focus,
            heat: self.combat.heat, prompt: self.combat.prompt.or(self.player.prompt), objective: self.world.objective, boss: self.enemies.boss(), lock, cover: self.world.cover(),
            reticle: self.combat.aim.is_some(), fps: self.fps };
        self.ui.grapple_mark = self.player.grapple_at.and_then(|p| project(&self.cam.cam, aspect, p));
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

    /// Holding forward must not bend the path: only the player turns the view.
    #[test]
    fn the_view_stays_where_it_is_and_a_new_game_is_new() {
        let Ok(gpu) = Gpu::new(None, (64, 64)) else { return eprintln!("no GPU: skipped") };
        let mut r = Renderer::new(&gpu, Quality::Low);
        let (mut g, mut audio) = (Game::new(&gpu, &mut r), Audio::new(None));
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

    /// A second game stands for the one that starts after Android ended the first.
    #[test]
    fn a_run_survives_the_end_of_the_process() {
        let Ok(gpu) = Gpu::new(None, (64, 64)) else { return eprintln!("no GPU: skipped") };
        let mut r = Renderer::new(&gpu, Quality::Low);
        let mut a = Game::new(&gpu, &mut r);
        a.ui.screen = Screen::Play;
        a.warp(3);
        (a.player.gems, a.player.medkits) = (7, 1);
        a.world.set_taken(&[0, 2]);
        a.leave(Some(1000));
        assert_eq!(a.ui.screen, Screen::Pause);
        let run = a.ui.saved_run().cloned();

        let mut b = Game::new(&gpu, &mut r);
        b.ui.set_run(run.clone());
        b.reopen(1000 + 2 * 60 * 60);
        assert_eq!(b.ui.screen, Screen::Title, "yesterday's game waits behind Continue");
        b.reopen(1060);
        assert_eq!((b.ui.screen, b.checkpoint, b.player.gems, b.player.medkits), (Screen::Pause, 3, 7, 1));
        assert_eq!(b.world.taken(), [0, 2]);

        b.leave(None);
        assert_eq!(b.ui.saved_run().map(|r| r.left), Some(None), "closed on purpose");
    }
}
