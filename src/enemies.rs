//! Stone temple guardians, the Colossus, and the people and dogs of the harbour: encounters, attack tokens, damage routing, drops and drawing.
mod bodies;
mod captain;
pub mod cat;
pub mod colossus;
pub mod drag;
pub mod forge;
pub mod guardian;
pub mod hazards;
mod hound;
pub mod jaguar;
mod nest;
pub(crate) use nest::Pocket;
pub mod models;
mod pack;
mod path;
pub mod pillar;
pub mod ragdoll;
pub mod raiders;
pub mod reel;
pub mod rig;
pub mod sculpt;
pub mod senses;
pub mod simurgh;
pub mod steer;
pub mod tear;
pub(crate) mod vermin;
mod wits;

use crate::{
    gpu::Gpu,
    render::Renderer,
    types::*,
    world::{
        Spawn, SpawnKind, Watch, World,
        loose::{Flight, Walker},
        physics::Physics,
    },
};
#[cfg(test)]
pub use bodies::Attack;
use colossus::Colossus;
use guardian::Guardian;
use hazards::Hazards;
use jaguar::Jaguar;
use models::{Models, jaguar::Beasts};
use raiders::Crew;
use senses::Noise;
use simurgh::Simurgh;
use tear::{Armour, Patience, Scraps, Tug};

/// At most this many guardians attack at the same time, and one more in a crowd of `CROWD`.
pub const MAX_ATTACKERS: usize = 2;
const CROWD: usize = 6;
/// Seconds between two pots, whoever throws them, and what sets their marker apart from the one of their owner's blows.
const POT_GAP: f32 = 4.5;
const POT: u32 = 8;
const ATTACK_GAP: f32 = 0.5;
/// Two blows never land closer together than this: one guard answers one blow.
const BEAT: f32 = 0.3;
/// Seconds without a new attack after one that got her.
const MERCY: f32 = 1.3;
/// How far the alarm of a guardian reaches others on watch.
const CALL: f32 = 12.0;
/// How far somebody sees that the others of its group are fighting.
const HELP: f32 = 26.0;
/// Ids leave room for the weak points of each body.
const ID_STEP: u32 = 16;
/// The only tip about tearing plates off.
const TIP: &str = "combat.hint_tear";

/// Turns to attack. A guardian holds a token from the approach to the end of its blow.
#[derive(Clone, Debug, Default)]
pub struct Tokens {
    holders: Vec<u32>,
    gap: f32,
    pots: f32,
    spare: usize,
    /// Seconds until the blow lands that was announced last.
    lands: f32,
}
impl Tokens {
    /// May a blow be announced that lands in `windup` seconds? If so, the others time theirs by it.
    pub fn beat(&mut self, windup: f32) -> bool {
        let free = (windup - self.lands).abs() >= BEAT;
        if free { self.lands = windup }
        free
    }
    pub fn take(&mut self, id: u32) -> bool {
        if self.holds(id) {
            return true;
        }
        if self.gap > 0.0 || self.holders.len() >= MAX_ATTACKERS + self.spare {
            return false;
        }
        self.gap = ATTACK_GAP;
        self.holders.push(id);
        true
    }
    pub fn may_throw(&self) -> bool {
        self.pots <= 0.0
    }
    pub fn thrown(&mut self) {
        self.pots = POT_GAP;
    }
    /// Does not wait for its turn; the others wait for this one.
    pub fn insist(&mut self, id: u32) {
        if !self.holds(id) {
            self.gap = ATTACK_GAP;
            self.holders.push(id);
        }
    }
    pub fn release(&mut self, id: u32) {
        self.holders.retain(|h| *h != id);
    }
    pub fn holds(&self, id: u32) -> bool {
        self.holders.contains(&id)
    }
    pub fn count(&self) -> usize {
        self.holders.len()
    }
}

/// What a guardian perceives and touches during one step.
pub struct Field<'a> {
    pub dt: f32,
    pub player: Vec3,
    pub player_vel: Vec3,
    pub crouching: bool,
    /// See `World::cover`.
    pub cover: f32,
    pub noises: &'a [Noise],
    pub ph: &'a Physics,
    /// Seconds that she has kept to the same spot, and whether she is down behind something right now.
    pub dug_in: f32,
    pub tucked: bool,
    /// Searches for a way that are still free in this step.
    pub paths: u32,
    /// Boss arena: centre and radius.
    pub arena: Option<(Vec3, f32)>,
    pub ev: &'a mut Vec<Event>,
    pub near_miss: &'a mut bool,
    hints: &'a mut Vec<&'static str>,
    /// What has been torn off and lies about.
    pub scraps: &'a mut Scraps,
}
impl<'a> Field<'a> {
    /// For tests of single parts.
    #[cfg(test)]
    pub(crate) fn bare(dt: f32, player: Vec3, ph: &'a Physics, arena: Option<(Vec3, f32)>, ev: &'a mut Vec<Event>, near_miss: &'a mut bool, hints: &'a mut Vec<&'static str>, scraps: &'a mut Scraps) -> Self {
        Self { dt, player, player_vel: Vec3::ZERO, crouching: false, cover: 0.0, dug_in: 0.0, tucked: false, paths: 0, noises: &[], ph, arena, ev, near_miss, hints, scraps }
    }
}
impl Field<'_> {
    pub fn hurt(&mut self, amount: f32, from: Vec3) {
        *self.near_miss = true;
        self.ev.push(Event::HurtPlayer { amount, from, melee: None });
    }
    pub fn sfx(&mut self, s: Sfx, at: Vec3) {
        self.ev.push(Event::Sfx(s, at));
    }
    pub fn burst(&mut self, b: Burst, at: Vec3, dir: Vec3) {
        self.ev.push(Event::Burst(b, at, dir));
    }
    /// Heavy blow on the floor.
    pub fn quake(&mut self, at: Vec3, force: f32) {
        let near = (1.0 - self.player.distance(at) / 30.0).clamp(0.2, 1.0);
        self.sfx(Sfx::BossSlam, at);
        self.burst(Burst::Explosion, at, Vec3::Y * 0.4);
        self.burst(Burst::Dust, at, Vec3::Y);
        self.ev.push(Event::Shake(force * near));
        self.ev.push(Event::Rumble(force * near, 0.35));
    }
    /// Each hint is shown once per game.
    pub fn hint(&mut self, key: &'static str) {
        if !self.hints.contains(&key) {
            self.hints.push(key);
            self.ev.push(Event::Hint(key));
        }
    }
}

/// Reward that floats for a moment and then flies to the player.
#[derive(Clone, Debug)]
struct Loot {
    kind: Pickup,
    pos: Vec3,
    vel: Vec3,
    t: f32,
}

/// State of one trigger zone.
#[derive(Clone, Copy, Debug, Default)]
struct Encounter {
    zone: u32,
    active: bool,
    /// Checkpoint that was current when the last guardian fell.
    cleared: Option<u32>,
}

#[derive(Default)]
pub struct Enemies {
    /// Others that she may shoot at, which somebody else looks after.
    pub extra: Vec<Target>,
    models: Models,
    crew: Crew,
    pub(crate) guardians: Vec<Guardian>,
    pub(crate) boss: Option<Colossus>,
    pub(crate) bird: Option<Simurgh>,
    pub(crate) jaguar: Option<Jaguar>,
    /// Bodies of the buried city.
    beasts: Beasts,
    /// Feet of the pillars that the jaguar can bring down, see `Level::pillars`.
    pub pillars: Vec<Vec3>,
    /// Her bracer threw its claws aside since the last step.
    turned_aside: bool,
    /// Her flashlight, if it is on.
    pub torch: Option<Torch>,
    pub(crate) hazards: Hazards,
    tokens: Tokens,
    drops: Vec<Loot>,
    encounters: Vec<Encounter>,
    spawns: Vec<Spawn>,
    pub(crate) defeated: u64,
    nest: nest::Nest,
    /// Duties by index in `spawns`.
    watches: Vec<(usize, Watch)>,
    crouching: bool,
    /// She has the blunderbuss: whoever falls may leave loads for it.
    pub loads: bool,
    cover: f32,
    /// See `Player::tucked`.
    pub tucked: bool,
    /// Where she stopped, and for how long she has been around there.
    spot: (Vec3, f32),
    spider: Option<vermin::Body>,
    /// No tall grass around her: nothing to explain about hiding in it.
    bare: bool,
    checkpoint: u32,
    hints: Vec<&'static str>,
    scraps: Scraps,
    /// The hook in something, as long as somebody pulls at it.
    tug: Option<Tug>,
    patience: Patience,
    player: Vec3,
    near_miss: bool,
    time: f32,
}

impl Enemies {
    pub fn new(gpu: &Gpu, r: &mut Renderer) -> Self {
        Self { models: Models::new(gpu, r), ..Default::default() }
    }
    /// Loads the bodies that only some levels need.
    pub fn enlist(&mut self, gpu: &Gpu, r: &mut Renderer, spawns: &[Spawn]) {
        self.crew.enlist(gpu, r, spawns);
        if spawns.iter().any(|s| s.kind == SpawnKind::Captain) {
            self.nest.load(gpu, r, false);
        }
        if self.spider.is_none() && spawns.iter().any(|s| s.kind == SpawnKind::Spider) {
            self.spider = Some(vermin::Body::new(gpu, r));
        }
        let any = |k: SpawnKind| spawns.iter().any(|s| s.kind == k);
        self.beasts.load(gpu, r, any(SpawnKind::Jaguar), any(SpawnKind::Cub), any(SpawnKind::Warrior));
    }

    pub(crate) fn load_mixed_nest(&mut self, gpu: &Gpu, r: &mut Renderer) { self.nest.load_mixed_nest(gpu, r); }
    pub(crate) fn load_dunes(&mut self, gpu: &Gpu, r: &mut Renderer) { self.nest.load(gpu, r, true); }
    pub(crate) fn pocket(&self) -> Option<Pocket> {
        self.nest.state
    }
    pub(crate) fn restore_pocket(&mut self, p: Option<Pocket>) {
        self.nest.restore(p);
    }
    pub(crate) fn watch_pocket(&mut self, dt: f32, player: Vec3, manual: bool, docked: bool, ph: &Physics, ev: &mut Vec<Event>) {
        self.nest.advance(dt, player, manual, docked, ph, ev);
    }
    pub(crate) fn remember(&mut self, id: u32) -> Option<SpawnKind> {
        let index = (id / ID_STEP).checked_sub(1)?;
        let spawn = self.spawns.get(index as usize)?;
        self.defeated |= 1u64.checked_shl(index)?;
        Some(spawn.kind)
    }

    pub(crate) fn prepare(&mut self, w: &World) {
        if self.spawns.len() != w.spawns.len() {
            self.watches = w.watches.clone();
            self.pillars = w.pillars.clone();
            self.populate(&w.spawns);
        }
    }

    pub fn update(&mut self, dt: f32, player: Vec3, w: &World, ph: &Physics, ev: &mut Vec<Event>) {
        self.prepare(w);
        (self.crouching, self.cover) = (w.guest.crouching, w.cover());
        self.bare = !w.grass_near(player, 14.0);
        let arena = (w.boss_radius > 1.0).then_some((w.boss_center, w.boss_radius));
        self.simulate(dt, player, arena, ph, ev);
        for g in self.guardians.iter_mut().filter(|g| g.awake()) {
            if w.overgrown(g.pos) && g.wade(dt) {
                ev.push(Event::Sfx(Sfx::Rustle, g.pos + Vec3::Y * 0.6));
            }
        }
    }

    /// One fixed step without a `World`, so tests can run it on its own.
    pub(crate) fn simulate(&mut self, dt: f32, player: Vec3, arena: Option<(Vec3, f32)>, ph: &Physics, ev: &mut Vec<Event>) {
        self.time += dt;
        self.near_miss = false;
        self.tokens.gap -= dt;
        self.tokens.pots -= dt;
        self.tokens.lands -= dt;
        self.tokens.spare = usize::from(self.guardians.iter().filter(|g| g.hunting()).count() >= CROWD);
        self.spot = if steer::flat(player - self.spot.0).length() < 2.6 && (player.y - self.spot.0.y).abs() < 1.5 { (self.spot.0, self.spot.1 + dt) } else { (player, 0.0) };
        // A jump of several metres in one step is a teleport, not a velocity.
        let moved = player - self.player;
        let player_vel = if moved.length() < 1.0 { moved / dt } else { Vec3::ZERO };
        self.player = player;
        let inbox = self.read_events(ev);

        let mut f = Field {
            dt, player, player_vel, crouching: self.crouching, cover: self.cover, dug_in: self.spot.1, tucked: self.tucked, paths: 1, noises: &inbox.noises, ph, arena, ev, near_miss: &mut self.near_miss,
            hints: &mut self.hints, scraps: &mut self.scraps,
        };
        for zone in inbox.zones {
            if let Some(e) = self.encounters.iter_mut().find(|e| e.zone == zone && !e.active && e.cleared.is_none()) {
                e.active = true;
                self.guardians.iter_mut().filter(|g| g.zone == zone).for_each(|g| g.wake(&mut f));
                self.boss.iter_mut().filter(|b| b.zone == zone).for_each(|b| b.wake(&mut f));
                self.bird.iter_mut().filter(|b| b.zone == zone).for_each(|b| b.wake(&mut f));
                self.jaguar.iter_mut().filter(|b| b.zone == zone).for_each(|b| b.wake(&mut f));
            }
        }
        for h in inbox.hits {
            if let Some(g) = self.guardians.iter_mut().find(|g| g.id == h.id) {
                g.damage(&mut f, &mut self.tokens, &mut self.hazards, h);
            } else if let Some(b) = self.boss.as_mut().filter(|b| (b.id..b.id + ID_STEP).contains(&h.id)) {
                b.damage(&mut f, &mut self.hazards, h.id - b.id, h.amount, h.at, h.dir);
            } else if let Some(b) = self.bird.as_mut().filter(|b| (b.id..b.id + ID_STEP).contains(&h.id)) {
                b.damage(&mut f, &mut self.hazards, h.id - b.id, h.amount, h.at, h.dir);
            } else if let Some(b) = self.jaguar.as_mut().filter(|b| (b.id..b.id + ID_STEP).contains(&h.id)) {
                b.damage(&mut f, &mut self.hazards, h.id - b.id, h.amount, h.at, h.dir);
            }
        }
        if std::mem::take(&mut self.turned_aside) && let Some(b) = &mut self.jaguar {
            b.parried(&mut f, &mut self.hazards);
        }
        // Without him nobody wants to fight on.
        if self.guardians.iter().any(|g| g.kind == SpawnKind::Captain && g.fell_now()) {
            self.guardians.iter_mut().filter(|g| g.awake()).for_each(|g| g.lose_heart(&mut self.tokens, &mut self.hazards));
        }
        pack::surround(&mut self.guardians, player);
        wits::lines_of_fire(&mut self.guardians, player);
        let crowd = crowding(&self.guardians);
        for (g, push) in self.guardians.iter_mut().zip(crowd) {
            g.update(&mut f, push, &mut self.tokens, &mut self.hazards);
        }
        for (id, at, dir) in reel::ram(&mut self.guardians) {
            let hit = Blow { id, amount: reel::ram_damage(), at, dir, by_hand: true, how: Some(Strike::Legs) };
            self.guardians.iter_mut().filter(|g| g.id == id).for_each(|g| {
                g.damage(&mut f, &mut self.tokens, &mut self.hazards, Blow { ..hit });
            });
        }
        pass_the_alarm(&mut self.guardians, player, dt);
        self.crew.follow(dt, &self.guardians, player, ph);
        teach(&self.guardians, self.bare, &mut f);
        let tug = self.tug.take();
        if let Some(b) = &mut self.boss {
            b.tug = tug;
            b.update(&mut f, &mut self.hazards);
        }
        if let Some(b) = &mut self.bird {
            b.tug = tug;
            b.update(&mut f, &mut self.hazards, self.torch.as_ref());
        }
        if let Some(b) = &mut self.jaguar {
            b.tug = tug;
            let litter = |g: &&mut Guardian| g.kind == SpawnKind::Cub && g.zone == b.zone && g.awake();
            b.litter = self.guardians.iter_mut().filter(litter).count();
            if matches!(b.mode, jaguar::Mode::Dying) {
                self.guardians.iter_mut().filter(litter).for_each(|g| g.crumble(&mut f, &mut self.tokens, &mut self.hazards));
            }
            b.update(&mut f, &mut self.hazards, self.torch.as_ref());
            for n in 0..b.calls {
                // Their ids come after those of the level.
                let id = (self.spawns.len() as u32 + 1 + n) * ID_STEP;
                let (pos, yaw) = b.den(f.ph, n);
                let mut cub = Guardian::new(id, SpawnKind::Cub, b.zone, pos, yaw);
                cub.wake(&mut f);
                self.guardians.push(cub);
            }
        }
        self.hazards.update(&mut f);
        // Whoever was hit gets a moment to find her feet before the next one comes in.
        if f.ev.iter().any(|e| matches!(e, Event::HurtPlayer { .. })) {
            self.tokens.gap = self.tokens.gap.max(MERCY);
        }
        let mut scraps = std::mem::take(f.scraps);
        scraps.update(&mut f);
        *f.scraps = scraps;
        // Nobody tells her what to do with a loose plate until she has let quite a few chances go by.
        let chance = [self.boss.as_ref().and_then(Colossus::anchor), self.bird.as_ref().and_then(Simurgh::anchor), self.jaguar.as_ref().and_then(Jaguar::anchor)];
        if self.patience.watch(dt, chance.iter().any(Option::is_some) && tug.is_none()) {
            f.hint(TIP);
        }
        self.drops.retain_mut(|d| d.advance(&mut f));
        self.close_encounters();
        self.reward(dt, ev);
    }

    pub(crate) fn populate(&mut self, spawns: &[Spawn]) {
        self.spawns = spawns.to_vec();
        self.encounters.clear();
        for s in spawns {
            if !self.encounters.iter().any(|e| e.zone == s.zone) {
                self.encounters.push(Encounter { zone: s.zone, ..Default::default() });
            }
        }
        self.respawn();
    }
    /// Rebuilds every guardian whose encounter is not cleared.
    fn respawn(&mut self) {
        self.guardians.clear();
        self.boss = None;
        self.bird = None;
        self.jaguar = None;
        for (k, s) in self.spawns.iter().enumerate() {
            let cleared = self.encounters.iter().any(|e| e.zone == s.zone && e.cleared.is_some());
            let id = (k as u32 + 1) * ID_STEP;
            match s.kind {
                _ if cleared || self.defeated & 1u64.checked_shl(k as u32).unwrap_or(0) != 0 => {}
                SpawnKind::Colossus => self.boss = Some(Colossus::new(id, s.zone, s.pos, s.yaw)),
                SpawnKind::Simurgh => self.bird = Some(Simurgh::new(id, s.zone, s.pos, s.yaw)),
                SpawnKind::Jaguar => self.jaguar = Some(Jaguar::new(id, s.zone, s.pos, s.yaw, &self.pillars)),
                kind => {
                    let watch = self.watches.iter().find(|(i, _)| *i == k).map(|(_, w)| *w);
                    let mut g = Guardian::new(id, kind, s.zone, s.pos, s.yaw);
                    if let Some(w) = watch { g.post(w) }
                    self.guardians.push(g);
                }
            }
        }
    }

    /// Hits are consumed here: the event list may live for several fixed steps and must not count twice.
    fn read_events(&mut self, ev: &mut Vec<Event>) -> Inbox {
        let by_hand = ev.iter().any(|e| matches!(e, Event::Sfx(Sfx::MeleeHit, _)));
        let mut inbox = Inbox { noises: ev.iter().filter_map(senses::noise).collect(), ..Default::default() };
        let mut struck = None;
        ev.retain(|e| match e {
            Event::HitEnemy { id, amount, at, dir } => {
                let how = struck.take().filter(|(s, _)| s == id).map(|(_, how)| how);
                inbox.hits.push(Blow { id: *id, amount: *amount, at: *at, dir: *dir, by_hand, how });
                false
            }
            Event::Struck(id, how) => {
                struck = Some((*id, *how));
                false
            }
            Event::Trigger(zone) => {
                inbox.zones.push(*zone);
                true
            }
            Event::Checkpoint(id) | Event::Progress(id) => {
                self.checkpoint = *id;
                true
            }
            _ => true,
        });
        inbox
    }

    fn close_encounters(&mut self) {
        for e in self.encounters.iter_mut().filter(|e| e.cleared.is_none()) {
            // Guards stand there before their zone is called, and can be dealt with from afar.
            let mut posted = self.guardians.iter().filter(|g| g.zone == e.zone).peekable();
            let early = posted.peek().is_some() && posted.all(|g| g.watch.is_some() && !g.exposed());
            if !e.active && !early {
                continue;
            }
            let standing = self.guardians.iter().any(|g| g.zone == e.zone && g.awake());
            let boss = self.boss.as_ref().is_some_and(|b| b.zone == e.zone && b.awake()) || self.bird.as_ref().is_some_and(|b| b.zone == e.zone && b.awake())
                || self.jaguar.as_ref().is_some_and(|b| b.zone == e.zone && b.awake());
            if !standing && !boss {
                e.active = false;
                e.cleared = Some(self.checkpoint);
            }
        }
    }

    /// Drops for the guardians that fell in this step. The last one of a group leaves a medkit.
    fn reward(&mut self, dt: f32, ev: &[Event]) {
        for e in ev {
            let Event::EnemyDied(id) = e else { continue };
            let Some(g) = self.guardians.iter().find(|g| g.id == *id && matches!(g.mode, guardian::Mode::Dying | guardian::Mode::Flee) && g.t < dt * 1.5) else { continue };
            let last = !self.guardians.iter().any(|o| o.zone == g.zone && o.awake());
            if matches!(g.kind, SpawnKind::Hound | SpawnKind::Cub | SpawnKind::Spider) && !last {
                continue;
            }
            if g.kind == SpawnKind::Captain && !self.loads {
                self.drops.push(Loot { kind: Pickup::Blunderbuss, pos: g.center(), vel: vec3(0.8, 4.2, 0.0), t: -0.5 });
            }
            // By its place in the level, not by chance: the same ones after every restart.
            let loads = self.loads && (g.kind == SpawnKind::Gunner || g.id / ID_STEP % 3 == 0);
            if loads {
                self.drops.push(Loot { kind: Pickup::Loads, pos: g.center(), vel: vec3(0.6, 3.8, 0.4), t: -0.15 });
            }
            let kind = if last || matches!(g.kind, SpawnKind::Brute | SpawnKind::Captain) { Pickup::Medkit } else { Pickup::Gem };
            self.drops.push(Loot { kind, pos: g.center(), vel: Vec3::Y * 3.5, t: 0.0 });
        }
    }

    // ---------- Queries ----------

    /// Teach guard on the approach of a visible melee attacker. A gunner,
    /// an archer or the Colossus would teach the wrong response.
    pub fn closing_in(&self, player: Vec3, ph: &Physics) -> bool {
        self.guardians.iter().any(|g| g.hunting() && g.exposed()
            && matches!(g.kind, SpawnKind::Sentinel | SpawnKind::Thug | SpawnKind::Hound | SpawnKind::Captain | SpawnKind::Cub | SpawnKind::Warrior | SpawnKind::Stalker | SpawnKind::Spider)
            && g.pos.distance_squared(player) < 5.5 * 5.5 && (g.pos.y - player.y).abs() < 1.5
            && g.clear_swing(ph, player))
            || self.jaguar.as_ref().is_some_and(|b| b.mode == jaguar::Mode::Stalk)
    }

    /// Crown and time to contact for the first visible, blockable blow.
    pub fn incoming(&self, ph: &Physics) -> Option<(Vec3, f32)> {
        self.guardians.iter().filter_map(|g| {
            let left = g.incoming(self.player)?;
            g.clear_swing(ph, self.player).then(|| (g.crown(), left))
        }).chain(self.jaguar.iter().filter_map(|b| b.incoming(self.player))).min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// Whose blow lands next, and where it stands.
    pub fn threat(&self, ph: &Physics) -> Option<(u32, Vec3)> {
        let men = self.guardians.iter().filter_map(|g| Some((g.incoming(self.player)?, g.id, g.pos))).filter(|(_, id, _)| {
            self.guardians.iter().any(|g| g.id == *id && g.clear_swing(ph, self.player))
        });
        men.chain(self.jaguar.iter().filter_map(|b| Some((b.incoming(self.player)?.1, b.id, b.pos))))
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))).map(|(_, id, at)| (id, at))
    }
    /// A blow from that direction would meet a shield.
    pub fn shielded(&self, id: u32, dir: Vec3) -> bool {
        self.guardians.iter().any(|g| g.id == id && g.blocks(dir))
    }

    /// Only the attacker whose weapon met her bracer loses its attack token.
    pub fn parried(&mut self, id: u32, dir: Vec3) {
        if let Some(g) = self.guardians.iter_mut().find(|g| g.id == id && g.awake()) {
            g.recoil(&mut self.tokens, &mut self.hazards, dir);
        }
        self.turned_aside |= self.jaguar.as_ref().is_some_and(|b| b.id == id);
    }

    /// Lets something lie in the air for a moment, like what the guardians leave.
    pub fn leave(&mut self, kind: Pickup, pos: Vec3) {
        self.drops.push(Loot { kind, pos, vel: Vec3::Y * 3.0, t: 0.0 });
    }
    pub fn targets(&self) -> Vec<Target> {
        let mut v: Vec<_> = self.guardians.iter().filter(|g| g.exposed()).map(Guardian::target).collect();
        self.nest.targets(&mut v);
        if let Some(b) = &self.boss {
            b.targets(&mut v);
        }
        if let Some(b) = &self.bird {
            b.targets(&mut v);
        }
        if let Some(b) = &self.jaguar {
            b.targets(&mut v);
        }
        v.extend(&self.extra);
        v
    }
    /// Who lies on the floor and will still be there in `lead` seconds.
    pub fn floored(&self, lead: f32) -> impl Iterator<Item = u32> {
        self.guardians.iter().filter(move |g| g.awake() && g.floored(lead)).map(|g| g.id)
    }
    /// Guardians that woke up to fight and still stand. The ones on watch only count while they are after her.
    pub fn alive(&self) -> usize {
        self.guardians.iter().filter(|g| g.awake() && !g.unaware()).count() + self.giants()
    }
    /// Bosses on their feet or wings.
    fn giants(&self) -> usize {
        self.boss.iter().filter(|b| b.awake()).count() + self.bird.iter().filter(|b| b.awake()).count() + self.jaguar.iter().filter(|b| b.awake()).count()
    }
    /// The air that the boss sets in motion where she stands, metres per second.
    pub fn gale(&self, ph: &Physics) -> Vec3 {
        self.bird.as_ref().map_or(Vec3::ZERO, |b| b.gale(self.player, ph))
    }
    /// How dark the boss makes the place, 0..1.
    pub fn gloom(&self) -> f32 {
        self.bird.as_ref().map_or(0.0, Simurgh::gloom).max(self.jaguar.as_ref().map_or(0.0, Jaguar::gloom))
    }
    /// The pillars that the boss has brought down, one bit each.
    pub fn rubble(&self) -> u32 {
        self.jaguar.as_ref().map_or(0, Jaguar::rubble)
    }
    #[cfg(test)]
    pub fn on_watch(&self, zone: u32) -> bool {
        self.guardians.iter().any(|g| g.zone == zone && g.awake() && g.unaware())
    }
    #[cfg(test)]
    pub fn zones_for_test(&self) -> Vec<u32> {
        self.guardians.iter().map(|g| g.zone).collect()
    }
    #[cfg(test)]
    pub fn captain(&self) -> Option<u32> {
        self.guardians.iter().find(|g| g.kind == SpawnKind::Captain && g.awake()).map(|g| g.id)
    }
    /// The same for certain zones only: whoever else is still after her somewhere has no part in that fight.
    pub fn standing(&self, zones: &[u32]) -> usize {
        self.guardians.iter().filter(|g| zones.contains(&g.zone) && g.awake() && !g.unaware()).count() + self.giants()
    }
    pub fn in_combat(&self) -> bool {
        // A cub that lost her at a drop does not hold up the whole valley.
        let parted = |g: &Guardian| g.kind == SpawnKind::Cub && (g.pos.y - self.player.y).abs() > 7.0;
        let close = |g: &Guardian| g.hunting() && g.pos.distance(self.player) < 34.0 && !parted(g);
        self.guardians.iter().any(close) || self.boss.as_ref().is_some_and(Colossus::fighting) || self.bird.as_ref().is_some_and(Simurgh::fighting)
            || self.jaguar.as_ref().is_some_and(Jaguar::fighting)
    }
    /// (name as i18n key, health 0..1, phase)
    pub fn boss(&self) -> Option<(&'static str, f32, u8)> {
        let captain = self.guardians.iter().find(|g| g.kind == SpawnKind::Captain && g.hunting());
        let colossus = self.boss.as_ref().filter(|b| b.fighting()).map(|b| ("enemy.colossus", b.health(), b.phase));
        let simurgh = self.bird.as_ref().filter(|b| b.fighting()).map(|b| ("enemy.simurgh", b.health(), b.phase));
        let jaguar = self.jaguar.as_ref().filter(|b| b.fighting()).map(|b| ("enemy.jaguar", b.health(), b.phase));
        colossus.or(simurgh).or(jaguar).or_else(|| captain.map(|g| ("enemy.captain", g.health(), 1 + u8::from(g.desperate()))))
    }
    /// Whether hitting that target deals extra damage or is the only thing that works right now.
    pub fn is_weak_point(&self, id: u32) -> bool {
        let part = |b: u32| id > b && id < b + ID_STEP;
        self.boss.as_ref().is_some_and(|b| part(b.id)) || self.bird.as_ref().is_some_and(|b| part(b.id))
            || self.jaguar.as_ref().is_some_and(|b| (b.id + jaguar::part::GEM..=b.id + jaguar::part::HEART).contains(&id))
    }
    /// An attack swept past the player during the last step, whether it hit or not. Feeds the perfect dodge.
    pub fn near_miss(&self) -> bool {
        self.near_miss
    }
    // ---------- Tearing off ----------

    /// The grip of whatever the hook can tear off now. Nothing as soon as it is off.
    pub fn grapple_anchor(&self) -> Option<Vec3> {
        self.giant_anchor().or_else(|| self.buckler().and_then(Guardian::buckle))
    }
    fn giant_anchor(&self) -> Option<Vec3> {
        self.boss.as_ref().and_then(Colossus::anchor).or_else(|| self.bird.as_ref().and_then(Simurgh::anchor)).or_else(|| self.jaguar.as_ref().and_then(Jaguar::anchor))
    }
    /// The warrior whose shield the hook would take: the closest one that turns it towards her.
    fn buckler(&self) -> Option<&Guardian> {
        let near = |g: &&Guardian| g.buckle().is_some() && (2.0..11.0).contains(&g.pos.distance(self.player));
        self.guardians.iter().filter(near).min_by(|a, b| a.pos.distance_squared(self.player).total_cmp(&b.pos.distance_squared(self.player)))
    }
    /// What the button does there, as an i18n key.
    pub fn yank_prompt(&self) -> &'static str {
        if self.jaguar.as_ref().and_then(Jaguar::anchor).is_some() {
            "combat.prompt_collar"
        } else if self.giant_anchor().is_some() {
            "combat.prompt_yank"
        } else {
            "combat.prompt_buckler"
        }
    }
    /// Pulls that it takes: what holds on a giant does not give way at once.
    pub fn pulls(&self) -> u8 {
        if self.giant_anchor().is_some() { 2 } else { 1 }
    }
    /// The hook is in it. To be said again in every step; a giant does nothing else meanwhile.
    pub fn tug(&mut self, t: Tug) {
        self.tug = Some(t);
    }
    /// The hook finds its hold.
    pub fn bite(&mut self, ph: &Physics, ev: &mut Vec<Event>) {
        self.at_anchor(ph, ev, |f, at, way, _| tear::bite(f, at, way));
    }
    /// A pull that it withstands.
    pub fn groan(&mut self, ph: &Physics, ev: &mut Vec<Event>) {
        let way = self.giant_anchor().map(|at| (self.player - at).normalize_or(Vec3::Z));
        self.at_anchor(ph, ev, |f, at, way, big| tear::groan(f, at, way, if big { 1.0 } else { 0.3 }));
        if let Some(way) = way {
            self.boss.iter_mut().for_each(|b| b.rig.kick(way * 2.6));
            self.bird.iter_mut().for_each(|b| b.rig.kick(way * 1.8));
        }
    }
    fn at_anchor(&mut self, ph: &Physics, ev: &mut Vec<Event>, act: impl Fn(&mut Field, Vec3, Vec3, bool)) {
        let Some(at) = self.grapple_anchor() else { return };
        let big = self.giant_anchor().is_some();
        let way = (self.player + Vec3::Y - at).normalize_or(Vec3::Z);
        act(&mut self.field(ph, ev), at, way, big);
    }
    fn field<'a>(&'a mut self, ph: &'a Physics, ev: &'a mut Vec<Event>) -> Field<'a> {
        Field {
            dt: 0.0, player: self.player, player_vel: Vec3::ZERO, crouching: false, cover: 0.0, dug_in: 0.0, tucked: false, paths: 0, noises: &[], ph, arena: None, ev, near_miss: &mut self.near_miss,
            hints: &mut self.hints, scraps: &mut self.scraps,
        }
    }
    /// Off it comes. Does nothing if nothing can be torn off any more.
    pub fn yank(&mut self, ph: &Physics, ev: &mut Vec<Event>) {
        let giant = self.giant_anchor().is_some();
        let buckler = if giant { None } else { self.buckler().map(|g| g.id) };
        if giant {
            self.patience.learn();
            ev.push(Event::Unhint(TIP));
        }
        self.tug = None;
        let (player, player_vel) = (self.player, Vec3::ZERO);
        let mut f = Field {
            dt: 0.0, player, player_vel, crouching: false, cover: 0.0, dug_in: 0.0, tucked: false, paths: 0, noises: &[], ph, arena: None, ev, near_miss: &mut self.near_miss,
            hints: &mut self.hints, scraps: &mut self.scraps,
        };
        self.boss.iter_mut().for_each(|b| b.yank(&mut f));
        self.bird.iter_mut().for_each(|b| b.yank(&mut f));
        self.jaguar.iter_mut().for_each(|b| b.yank(&mut f, &mut self.hazards));
        if let Some(g) = self.guardians.iter_mut().find(|g| Some(g.id) == buckler) {
            g.disarm(&mut f, &mut self.tokens, &mut self.hazards);
        }
    }
    /// Where the plate is that came off last.
    pub fn torn(&self) -> Option<Vec3> {
        self.scraps.0.last().map(|s| s.joint.pos)
    }
    /// The plates of the boss, for its health bar.
    pub fn armour(&self) -> Option<Armour> {
        self.boss.as_ref().filter(|b| b.fighting()).and_then(Colossus::armour).or_else(|| self.bird.as_ref().filter(|b| b.fighting()).map(Simurgh::armour))
            .or_else(|| self.jaguar.as_ref().filter(|b| b.fighting()).map(Jaguar::armour))
    }
    /// What lies about after having been torn off.
    #[cfg(test)]
    pub(crate) fn scraps(&self) -> &[tear::Scrap] {
        &self.scraps.0
    }
    /// The room that the body of a boss takes: points on the axis of each part, and its radius.
    fn columns(&self) -> impl Iterator<Item = (Vec3, f32)> + '_ {
        self.boss.iter().flat_map(Colossus::columns).chain(self.bird.iter().flat_map(Simurgh::columns)).chain(self.jaguar.iter().flat_map(Jaguar::columns))
    }
    /// How far a body of that radius standing at `p` has to move to leave the bodies of the others.
    pub fn push_out(&self, p: Vec3, radius: f32) -> Vec3 {
        let bodies = self.guardians.iter().filter(|g| g.exposed() || g.awake()).map(|g| (g.pos, g.radius() * 0.75));
        self.columns().chain(bodies).fold(Vec3::ZERO, |push, (c, r)| {
            let d = steer::flat(p - c);
            let depth = r + radius - d.length();
            let level = p.y < c.y + r.max(1.2) && p.y > c.y - 3.0;
            if depth > 0.0 && level { push + d.normalize_or(Vec3::Z) * depth } else { push }
        })
    }

    /// Everybody who walks, for the loose things in their way.
    pub fn walkers(&self) -> Vec<Walker> {
        let around = |g: &&Guardian| g.awake() && !g.offstage();
        let people = self.guardians.iter().filter(around).map(|g| Walker {
            id: Some(g.id), feet: g.pos, vel: g.velocity(), radius: g.radius() * 0.75, height: g.radius().max(0.5) * 3.4, heavy: g.kind == SpawnKind::Brute,
        });
        let boss = self.boss.iter().flat_map(|b| b.columns().map(|c| (c, b.velocity())));
        let jaguar = self.jaguar.iter().flat_map(|b| b.columns().map(|c| (c, b.velocity())));
        let columns = boss.chain(jaguar).map(|((feet, radius), vel)| Walker { id: None, feet, vel, radius, height: radius * 2.2, heavy: true });
        let stones = self.hazards.boulders.iter().map(|b| Walker { id: None, feet: b.pos - Vec3::Y * b.radius, vel: b.vel, radius: b.radius, height: b.radius * 2.0, heavy: true });
        people.chain(columns).chain(stones).collect()
    }
    /// Their bullets and darts in this step.
    pub fn flights(&self) -> Vec<Flight> {
        self.hazards.bolts.iter().map(|b| Flight { from: b.pos - b.vel * crate::game::STEP, to: b.pos, push: 2.6 }).collect()
    }
    /// Something loose flew into one of them: a jolt to be seen, and nothing else.
    pub fn flinch(&mut self, id: u32, vel: Vec3) {
        if let Some(g) = self.guardians.iter_mut().find(|g| g.id == id) {
            g.jolt(vel * 0.35);
        }
    }

    /// Back to a checkpoint of a level without an order. `won`: zones whose fight is over; `again`: those that start over. Whoever else fell
    /// stays down.
    pub fn reset_open(&mut self, checkpoint: u32, won: &[u32], again: &[u32]) {
        self.checkpoint = checkpoint;
        for e in &mut self.encounters {
            e.active = false;
            if won.contains(&e.zone) {
                e.cleared = Some(0);
            } else if again.contains(&e.zone) {
                e.cleared = None;
            }
        }
        self.calm();
    }
    /// Everybody stands up again, for a new game.
    pub fn forget(&mut self) {
        self.defeated = 0;
        self.nest.restore(None);
        self.encounters.iter_mut().for_each(|e| e.cleared = None);
        self.hints.clear();
        self.patience = Patience::default();
    }

    /// Back to a checkpoint: encounters cleared before reaching it stay cleared, the rest start over.
    pub fn reset(&mut self, checkpoint: u32) {
        self.checkpoint = checkpoint;
        for e in &mut self.encounters {
            e.active = false;
            e.cleared = e.cleared.filter(|at| *at < checkpoint);
        }
        if checkpoint == 0 {
            self.hints.clear();
            self.patience = Patience::default();
        }
        self.calm();
    }
    fn calm(&mut self) {
        self.tokens = Tokens::default();
        self.hazards.clear();
        self.drops.clear();
        self.scraps.clear();
        self.tug = None;
        self.near_miss = false;
        self.respawn();
    }
}

#[derive(Default)]
struct Inbox {
    zones: Vec<u32>,
    hits: Vec<Blow>,
    noises: Vec<Noise>,
}
/// `dir` is the direction of travel.
pub struct Blow {
    id: u32,
    amount: f32,
    at: Vec3,
    dir: Vec3,
    /// Not a shot.
    by_hand: bool,
    how: Option<Strike>,
}

/// Whoever finds her calls the others on watch: they come to look.
fn pass_the_alarm(all: &mut [Guardian], her: Vec3, dt: f32) {
    for k in 0..all.len() {
        let from = all[k].pos;
        if all[k].raised_alarm(dt) {
            all.iter_mut().filter(|o| o.unaware() && o.awake() && o.pos.distance(from) < CALL).for_each(|o| o.senses.hear(her, 1.0));
        }
        // Who was called to a fight does not walk up and down while the others are in the middle of it.
        if all[k].hunting() {
            let zone = all[k].zone;
            all.iter_mut().filter(|o| o.zone == zone && o.pos.distance(from) < HELP).for_each(|o| o.join(her));
        }
    }
}

/// Explains how to hide next to the first guardian on watch. What to do with it is up to her.
fn teach(all: &[Guardian], bare: bool, f: &mut Field) {
    if !bare && all.iter().any(|g| g.on_rounds() && g.pos.distance(f.player) < 18.0) {
        f.hint("stealth.crouch");
    }
}

/// Mutual repulsion so guardians do not stack.
fn crowding(all: &[Guardian]) -> Vec<Vec3> {
    let push = |a: &Guardian, b: &Guardian| {
        let d = steer::flat(a.pos - b.pos);
        let gap = a.radius() + b.radius() + 0.9;
        d.normalize_or(yaw_dir(a.id as f32)) * (gap - d.length()).clamp(0.0, 1.0) * 2.4
    };
    all.iter().map(|a| all.iter().filter(|b| b.id != a.id && b.awake()).map(|b| push(a, b)).sum()).collect()
}

impl Loot {
    fn advance(&mut self, f: &mut Field) -> bool {
        self.t += f.dt;
        let to = f.player + Vec3::Y - self.pos;
        if self.t < 0.8 {
            self.vel *= (-f.dt * 4.0).exp();
        } else {
            self.vel = to.normalize_or_zero() * (4.0 + 14.0 * (self.t - 0.8));
        }
        self.pos += self.vel * f.dt;
        if self.t < 0.8 || to.length() > 0.7 {
            return true;
        }
        f.ev.push(Event::Pickup(self.kind));
        f.sfx(match self.kind {
            Pickup::Gem => Sfx::Gem,
            Pickup::Loads | Pickup::Blunderbuss => Sfx::Lever,
            _ => Sfx::Heal,
        }, self.pos);
        f.burst(if self.kind != Pickup::Medkit { Burst::Sparkle } else { Burst::Heal }, self.pos, Vec3::ZERO);
        false
    }
}

mod view;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod gallery;
#[cfg(test)]
mod studio;
