//! Everything that changes while playing: doors, platforms, plates, blocks, fights, triggers and pickups.
use super::{
    Usable, UseKind, World,
    level::{
        build::{Aabb, Action, Flag, Gate, Level, Mover, Power, SpikesDef},
        sky,
    },
    physics::Physics,
};
use crate::types::*;
use std::{
    collections::{BTreeSet, VecDeque},
    f32::consts::TAU,
};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Fight {
    #[default]
    Idle,
    /// Wave index and seconds since it was called.
    Wave(usize, f32),
    Won,
}

#[derive(Clone, Debug, Default)]
pub(super) struct State {
    pub time: f32,
    pub bearing: f32,
    pub well_time: f32,
    pub marks: super::marks::Marks,
    pub optics: super::level::orrery::Optics,
    pub choir: super::level::pass::Choir,
    pub tide: super::level::lagoon::Tide,
    pub rain: super::level::canopy::Rain,
    pub kiln: super::level::basalt::Kiln,
    pub city: super::level::roots::City,
    pub traffic: super::level::mine::Traffic,
    pub castle: super::level::keep::Clock,
    pub scales: super::level::necropolis::Scales,
    pub bells: super::level::harbour::Bells,
    pub bloom: super::level::court::Bloom,
    pub checkpoint: u32,
    /// Set from the profile on a return trip. A normal restart clears it.
    revisiting_aethra: bool,
    pub flags: BTreeSet<Flag>,
    /// 0 = shut, 1 = open.
    pub gates: Vec<f32>,
    pub levers: Vec<f32>,
    pub plates: Vec<bool>,
    pub taken: Vec<bool>,
    fired: Vec<bool>,
    fights: Vec<Fight>,
    /// Seconds since each block was last pushed.
    rest: Vec<f32>,
    /// Seconds since she stepped on each slab that breaks away, counted while it is loose.
    pub tiles: Vec<Option<f32>>,
    /// Which spikes are out.
    out: Vec<bool>,
    /// Seconds left of what does not last.
    pub clocks: Vec<(Flag, f32)>,
    /// Checkpoints she has been at, where they have no order.
    pub known: BTreeSet<u32>,
    reset_blocks: bool,
    says: VecDeque<&'static str>,
    hints: VecDeque<&'static str>,
    say_wait: f32,
    hint_wait: f32,
}

/// Distance at which a block counts as resting on a plate.
const ON_PLATE: f32 = 0.42;

pub fn gate_open(g: &Gate, flags: &BTreeSet<Flag>) -> bool {
    match (g.open_when, g.shut_when) {
        (Some(o), Some(s)) => !flags.contains(&s) || flags.contains(&o),
        (Some(o), None) => flags.contains(&o),
        (None, Some(s)) => !flags.contains(&s),
        (None, None) => true,
    }
}
pub fn gate_pos(g: &Gate, open: f32) -> Vec3 {
    g.pos + g.travel * (open * open * (3.0 - 2.0 * open))
}
/// Loose slabs: how long they hold, when they are gone and when they are whole again.
pub const HOLDS: f32 = 0.7;
const GONE: f32 = 1.9;
const RETURNS: f32 = 6.0;
const WHOLE: f32 = 6.8;
/// Where a slab is that broke away `t` seconds ago. `None`: out of sight.
pub fn tile_offset(t: Option<f32>, time: f32) -> Option<Vec3> {
    let Some(t) = t else { return Some(Vec3::ZERO) };
    if t < HOLDS {
        return Some(vec3((time * 61.0).sin(), (time * 47.0).sin() * 0.5, (time * 53.0).cos()) * 0.03 * (t / HOLDS));
    }
    let fallen = t - HOLDS;
    match t {
        t if t < GONE => Some(Vec3::Y * -8.0 * fallen * fallen),
        t if t < RETURNS => None,
        t => Some(Vec3::Y * -2.4 * (1.0 - ((t - RETURNS) / (WHOLE - RETURNS)).min(1.0)).powi(2)),
    }
}
/// How far spikes are out, 0..1. They show their tips for a moment before they come.
pub fn spikes_out(s: &SpikesDef, time: f32) -> f32 {
    let t = (time / s.period + s.phase).fract() * s.period;
    let (warn, up, down) = (s.period - 1.5, s.period - 0.95, s.period - 0.12);
    match t {
        t if t < warn => 0.0,
        t if t < up => 0.14,
        t if t < down => (0.14 + (t - up) * 12.0).min(1.0),
        t => (1.0 - (t - down) / 0.12).max(0.0),
    }
}
/// Ping-pong with a pause at both ends.
pub fn mover_pos(m: &Mover, time: f32) -> Vec3 {
    let t = ((time / m.period + m.phase) * TAU).cos();
    let k = (0.5 - t * 0.62).clamp(0.0, 1.0);
    m.a.lerp(m.b, k * k * (3.0 - 2.0 * k))
}

impl State {
    pub fn new(level: &Level) -> Self {
        Self {
            bearing: super::level::keep::bearing(&Default::default()),
            gates: vec![0.0; level.gates.len()],
            levers: vec![0.0; level.levers.len()],
            plates: vec![false; level.plates.len()],
            taken: vec![false; level.items.len()],
            fired: vec![false; level.triggers.len()],
            fights: vec![Fight::Idle; level.encounters.len()],
            rest: vec![9.0; level.blocks.len()],
            tiles: vec![None; level.tiles.len()],
            out: vec![false; level.spikes.len()],
            ..Default::default()
        }
    }
    pub fn has(&self, f: Flag) -> bool {
        self.flags.contains(&f)
    }
    pub fn platform(&self, m: &Mover) -> Vec3 {
        if let Some(at) = self.choir.position(m) { return at; }
        if let Some(at) = self.rain.position(m) { return at; }
        if let Some(p) = self.city.position(m) { return p; }
        if m.requires == Some(Flag::SluiceOpen) { return self.bells.basket(); }
        if m.requires == Some(Flag::PinTaken) { return self.bells.carriage(); }
        if m.requires == Some(Flag::RibSocket) { return self.kiln.platform(m); }
        if m.requires == Some(Flag::FalconPerch) { return self.castle.platform(m); }
        if m.requires == Some(Flag::TrackShoe) {
            return self.optics.car.position();
        }
        if self.has(Flag::ClockStopped) || m.requires.is_some_and(|f| !self.has(f)) { m.a } else { mover_pos(m, self.time) }
    }
    pub fn powered(&self, p: Power) -> bool {
        match p {
            Power::Plate(k) => self.plates[k],
            Power::Flag(f) => self.has(f),
        }
    }
}

/// Reading time of a line, so that lines never step on each other.
fn reading_time(key: &str) -> f32 {
    1.8 + crate::i18n::t(key).chars().count() as f32 * 0.055
}

impl World {
    pub(crate) fn revisit_aethra(&mut self) {
        self.state.revisiting_aethra = true;
    }

    pub(super) fn tick(&mut self, dt: f32, ph: &mut Physics, player: Vec3, alive: usize, ev: &mut Vec<Event>) {
        self.state.time += dt;
        self.state.bloom.tick(dt, ev);
        if self.state.has(Flag::CitySeal) { self.state.well_time = (self.state.well_time + dt).min(6.); }
        let before = self.lasting();
        if let Some(stock) = &self.level.stock {
            if self.state.has(Flag::PumpDrain) { self.state.well_time = (self.state.well_time - dt).max(2.); }
            self.state.traffic.tick(dt, &mut self.state.flags, ev);
            self.objective = super::level::mine::objective(&self.state.flags);
            self.state.traffic.chains(player, self.guest.crouching, ev);
            if self.state.has(Flag::JawLift) { self.state.traffic.hoist(stock,player,dt,ev); }
            for (i,cage) in stock.cages.iter().enumerate(){
                let pose = self.state.traffic.platform(cage,i);
                for col in [cage.col,cage.rails] { ph.set_pose(self.cols[col], pose, Quat::IDENTITY); }
            }
            let p = self.state.traffic.car(&self.state.flags);
            ph.set_pose(self.cols[stock.collider], p, super::level::mine::heading());
            self.usables[stock.brake as usize].pos = p + super::level::mine::brake_pos();
        }
        if self.level.wards.is_some() {
            self.state.city.tick(self.state.time, dt, player, &mut self.state.flags, ev);
            self.objective = super::level::roots::objective(&self.state.flags, self.state.checkpoint);
        }
        if let Some(wards) = &self.level.wards {
            wards.bars(&self.state.city, |i, bar| self.poles[i] = bar);
        }
        if self.level.molds.is_some() {
            if self.state.has(Flag::SaltFlap) { self.state.well_time = (self.state.well_time - dt).max(4.); }
            self.state.kiln.tick(self.state.time, dt, player, &self.state.flags, ev);
            self.objective = super::level::basalt::objective(&self.state.flags, self.state.checkpoint);
        }
        if self.level.loft.is_some() {
            self.state.choir.tick(dt, player, &self.state.flags, ev);
            self.objective = super::level::pass::objective(&self.state.flags);
        }
        if self.level.garden.is_some() {
            self.state.rain.tick(dt, player, &self.state.flags, ev);
            self.objective = super::level::canopy::objective(&self.state.flags);
        }
        if self.level.instruments.is_some() {
            self.state.optics.tick(dt, ev);
            self.state.optics.lower(dt, &self.state.flags, ev);
            if self.state.has(Flag::TrackShoe) {
                self.state.optics.car.step(dt, player, ev);
            }
            self.objective = super::level::orrery::objective(&self.state.flags);
            if self.state.has(Flag::MirrorDrain) { self.state.well_time = (self.state.well_time - dt).max(4.); }
        }
        if self.level.shoal.is_some() {
            self.state.tide.tick(dt, &mut self.state.flags, self.state.checkpoint, ev);
            self.objective = super::level::lagoon::objective(&self.state.flags);
            if self.state.has(Flag::AirLock) {
                self.state.well_time = (self.state.well_time - dt).max(2.);
            }
        }
        if let Some(d) = &self.level.drum {
            use super::level::keep;
            let s = &mut self.state;
            s.castle.tick(dt, player, &mut s.flags, ev);
            self.objective = keep::objective(&s.flags, s.checkpoint);
            s.bearing = keep::turn(s.bearing, &s.flags, dt);
            d.collision(&s.castle,s.bearing, |id,p,q|ph.set_pose(self.cols[id],p,q));
            self.usables[d.wheel as usize].pos = d.control(s.bearing);
        }
        if self.level.chapter == crate::chapter::Chapter::Harbour {
            let open = self.state.has(Flag::SluiceOpen);
            self.state.bells.fly(player, open, dt, ev);
        }
        self.move_platforms(ph);
        self.sync_apparatus(ph);
        self.move_gates(dt, ph, ev);
        self.settle_blocks(dt, ph);
        self.press_plates(player, ev);
        self.run_fights(dt, player, alive, ev);
        self.run_clocks(dt, player, ev);
        self.break_tiles(dt, ph, player, ev);
        self.run_spikes(player, ev);
        for (all, then) in &self.level.rules.joins {
            if all.iter().all(|f| self.state.has(*f)) {
                self.state.flags.insert(*then);
            }
        }
        if self.level.chapter == crate::chapter::Chapter::Harbour {
            self.state.bells.tick(dt, player, &mut self.state.flags, &self.state.taken, ev);
            for r in &self.level.rigging {
                if let Some((col, pitch)) = r.collision() {
                    let (pos, rot) = r.pose(&self.state.bells, &self.state.flags, self.state.time);
                    ph.set_pose(self.cols[col], pos, rot * pitch);
                }
            }
            self.objective = super::level::harbour::objective(&self.state.flags, player);
        }
        if self.level.chapter == crate::chapter::Chapter::Necropolis {
            self.weigh(dt, player, ev);
            for fig in &self.level.figures {
                if let Some((col, p, rot)) = fig.collider(&self.state.scales, &self.state.flags, self.state.time) {
                    ph.set_pose(self.cols[col], p, rot);
                }
            }
        }
        self.light_marks(dt, player, ph, ev);
        self.run_triggers(player, ev);
        self.collect(player, ev);
        self.talk(dt, ev);
        self.refresh_usables();
        self.keep(before, ev);
        self.env = sky::blend(&self.env, &self.light_at(player), 1.0 - (-dt * 2.2).exp());
        let local = sky::local(self.level.chapter, player, &self.state.flags);
        self.weather.tick(dt, self.level.chapter, player, self.state.time, self.env.indoor, local, ph);
        self.wind = sky::wind(self.level.chapter, player, self.state.time, self.weather.air.wind, &self.state.flags);
        self.gale = sky::gale(self.level.chapter, player, self.state.time, self.wind, &self.state.flags);
        self.feel(dt, player, ph);
    }

    /// Light and air at a place, as the deeds and the hour have made it.
    pub(crate) fn light_at(&self, p: Vec3) -> Environment {
        let mut env = sky::environment(self.level.chapter, p);
        if self.level.house.is_some() {
            env = self.home.daylight(env)
        }
        if self.level.wards.is_some() {
            self.state.city.sky(&mut env, p, &self.state.flags);
        }
        env
    }

    fn lasting(&self) -> usize {
        self.state.flags.iter().filter(|f| f.outlives_a_fall()).count()
    }
    /// Everything achieved is saved at once.
    fn keep(&self, before: usize, ev: &mut Vec<Event>) {
        if self.lasting() > before {
            ev.push(Event::Progress(self.state.checkpoint));
        }
    }

    /// Clockwork of the levers whose work does not last. It ticks faster towards the end.
    fn run_clocks(&mut self, dt: f32, ear: Vec3, ev: &mut Vec<Event>) {
        let s = &mut self.state;
        for (flag, left) in &mut s.clocks {
            let beat = |left: f32| (left / if left < 4.0 { 0.25 } else { 0.5 }).ceil();
            if beat(*left) != beat(*left - dt) {
                ev.push(Event::Sfx(Sfx::Tick, ear + Vec3::Y));
            }
            *left -= dt;
            if *left <= 0.0 {
                s.flags.remove(flag);
            }
        }
        s.clocks.retain(|c| c.1 > 0.0);
    }

    fn break_tiles(&mut self, dt: f32, ph: &mut Physics, player: Vec3, ev: &mut Vec<Event>) {
        for (d, t) in self.level.tiles.iter().zip(&mut self.state.tiles) {
            let v = (player - d.pos).abs();
            match t {
                None if v.x < d.half + 0.15 && v.z < d.half + 0.15 && v.y < 0.3 => {
                    *t = Some(0.0);
                    ev.push(Event::Sfx(Sfx::BlockPush, d.pos));
                    ev.push(Event::Burst(Burst::Dust, d.pos - Vec3::Y * 0.4, Vec3::Y * -0.4));
                }
                Some(s) => {
                    let old = *s;
                    *s += dt;
                    let passed = |at: f32| old < at && *s >= at;
                    if passed(HOLDS) {
                        ph.set_enabled(self.cols[d.col], false);
                        ev.push(Event::Sfx(Sfx::HardLand, d.pos));
                        ev.push(Event::Burst(Burst::Dust, d.pos - Vec3::Y * 0.4, Vec3::Y * -1.0));
                    }
                    if *s >= WHOLE {
                        *t = None;
                        ph.set_enabled(self.cols[d.col], true);
                    }
                }
                _ => {}
            }
        }
    }

    fn run_spikes(&mut self, player: Vec3, ev: &mut Vec<Event>) {
        for (d, out) in self.level.spikes.iter().zip(&mut self.state.out) {
            let k = spikes_out(d, self.state.time);
            let now = k > 0.4;
            if now && !*out {
                ev.push(Event::Sfx(Sfx::Spikes, d.pos));
            }
            *out = now;
            let v = (player - d.pos).abs();
            if now && v.x < d.half.x && v.z < d.half.y && v.y < 0.7 {
                // Back to where she came from.
                let from = player + self.guest.vel.with_y(0.0).normalize_or(Vec3::Z);
                ev.push(Event::HurtPlayer { amount: 0.3, from, melee: None });
            }
        }
    }

    fn sync_apparatus(&self, ph: &mut Physics) {
        let s = &self.state;
        for rotor in &self.level.rotors {
            ph.set_pose(self.cols[rotor.col], rotor.hub, rotor.rotation(s.time, s));
        }
        if let Some(city) = &self.level.wards {
            city.collision(&s.city, s.time, &s.flags, |col, p, q| ph.set_pose(self.cols[col], p, q));
        }
        if let Some(m) = &self.level.molds {
            m.collision(&s.kiln, s.time, &s.flags, |col, p, q| ph.set_pose(self.cols[col], p, q));
        }
        if let Some(m) = &self.level.instruments {
            for (col, (p, q)) in m.glass.into_iter().zip(m.mirrors(&s.optics)) {
                ph.set_pose(self.cols[col], p, q);
            }
        }
        if let Some(stock) = &self.level.stock {
            for (col, p) in stock.tubs.into_iter().zip([s.traffic.tub(), s.traffic.empty(&s.flags)]) {
                ph.set_pose(self.cols[col], p + Vec3::Y * 0.49, Quat::IDENTITY);
            }
        }
    }

    fn move_platforms(&mut self, ph: &mut Physics) {
        for m in &self.level.movers {
            ph.set_pose(self.cols[m.col], self.state.platform(m), Quat::IDENTITY);
        }
    }

    fn move_gates(&mut self, dt: f32, ph: &mut Physics, ev: &mut Vec<Event>) {
        for (g, open) in self.level.gates.iter().zip(&mut self.state.gates) {
            let goal = if gate_open(g, &self.state.flags) { 1.0 } else { 0.0 };
            if *open == goal {
                continue;
            }
            if *open == 1.0 - goal {
                ev.push(Event::Sfx(Sfx::DoorOpen, g.pos));
                ev.push(Event::Shake(0.15));
            }
            let step = dt / g.secs;
            *open = if goal > *open { (*open + step).min(goal) } else { (*open - step * 2.0).max(goal) };
            ph.set_pose(self.cols[g.col], gate_pos(g, *open), Quat::IDENTITY);
            let foot = g.pos.with_y(g.pos.y - g.travel.y.abs() * 0.45);
            if (self.state.time * 12.0).fract() < dt * 12.0 {
                ev.push(Event::Burst(Burst::Dust, foot, Vec3::Y * 0.3));
            }
        }
    }

    fn settle_blocks(&mut self, dt: f32, ph: &mut Physics) {
        if std::mem::take(&mut self.state.reset_blocks) {
            self.place_blocks(ph, false);
        }
        for (k, b) in self.blocks.iter_mut().enumerate() {
            self.state.rest[k] += dt;
            let Some(p) = self.level.plates.iter().find(|p| flat_distance(p.pos, b.pos) < 0.75) else { continue };
            let gap = (p.pos - b.pos).with_y(0.0);
            if self.state.rest[k] > 0.2 && gap.length() > 1e-3 {
                b.pos += gap.clamp_length_max(0.9 * dt);
                ph.set_pose(b.col, b.pos, Quat::IDENTITY);
            }
        }
    }

    fn press_plates(&mut self, player: Vec3, ev: &mut Vec<Event>) {
        let mut held = 0;
        let solved = self.level.rules.plates.is_some_and(|(key, _)| self.state.has(key));
        for (i, (p, down)) in self.level.plates.iter().zip(&mut self.state.plates).enumerate() {
            let block = if let Some(&key) = self.level.block_pawls.get(i) {
                let b = &self.blocks[i];
                // A boot can depress the pan but cannot engage the pawl.
                // Each carriage answers only to its own socket.
                let seated = flat_distance(p.pos, b.pos) < ON_PLATE
                    && (b.pos.y - b.half.y - p.pos.y).abs() < 0.15;
                if seated && !solved && self.state.flags.insert(key) {
                    ev.push(Event::Sfx(Sfx::Bell, p.pos));
                }
                seated
            } else {
                self.blocks.iter().any(|b| flat_distance(p.pos, b.pos) < ON_PLATE)
            };
            let d = (player - p.pos).abs();
            let now = block || (d.x < p.half && d.z < p.half && d.y < 0.4);
            held += block as usize;
            if now != *down {
                *down = now;
                ev.push(Event::Sfx(Sfx::PlateDown, p.pos));
                if now {
                    ev.push(Event::Burst(Burst::Magic, p.pos + Vec3::Y * 0.1, Vec3::Y));
                }
            }
        }
        let Some((flag, for_good)) = self.level.rules.plates else { return };
        let rail_ready = match flag {
            Flag::TrackShoe => self.state.has(Flag::StarDisk),
            Flag::BoarScreen => self.state.has(Flag::GuardSeat),
            Flag::Vent => self.state.has(Flag::Cloth),
            Flag::Diversion => self.state.has(Flag::Towline),
            // Standing on the drain makes it dip, but only the stopper
            // can hold it shut after the player walks away.
            Flag::NearStop => self.state.has(Flag::Beat) && self.blocks.iter().any(|b| {
                self.level.plates.iter().any(|p| flat_distance(p.pos,b.pos) < ON_PLATE)
            }),
            _ => true,
        };
        if held == self.level.plates.len() && rail_ready {
            self.state.flags.insert(flag);
        } else if !for_good.is_some_and(|f| self.state.has(f)) {
            self.state.flags.remove(&flag);
        }
    }

    // The checkpoint and the weapon drop can be a few frames apart.
    // Commit the captain's defeat even when the wave is still warming up.
    pub(crate) fn captain_fell(&mut self) {
        self.state.flags.insert(Flag::WharfWon);
        for (e, f) in self.level.encounters.iter().zip(&mut self.state.fights) {
            if e.won == Flag::WharfWon {
                *f = Fight::Won;
            }
        }
    }

    fn run_fights(&mut self, dt: f32, player: Vec3, alive: usize, ev: &mut Vec<Event>) {
        /// Time for a wave to appear before counting the survivors.
        const WARM_UP: f32 = 1.5;
        /// The last one of a wave this big does not make the next wait.
        const BIG: usize = 4;
        for (k, (e, f)) in self.level.encounters.iter().zip(&mut self.state.fights).enumerate() {
            match f {
                Fight::Idle if self.level.fight_locks.get(&k).is_some_and(|l| !self.state.flags.contains(l)) => {}
                Fight::Idle if e.zone.has(player) => {
                    ev.push(Event::Trigger(e.waves[0]));
                    self.state.flags.extend(e.seals);
                    *f = Fight::Wave(0, 0.0);
                }
                Fight::Wave(k, t) => {
                    *t += dt;
                    let more = e.waves.len() > *k + 1;
                    let big = || self.level.spawns.iter().filter(|s| s.zone == e.waves[*k]).count() >= BIG;
                    if *t < WARM_UP || alive > usize::from(more && big()) {
                        continue;
                    }
                    if let Some(next) = e.waves.get(*k + 1) {
                        ev.push(Event::Trigger(*next));
                        *f = Fight::Wave(*k + 1, 0.0);
                    } else {
                        self.state.flags.insert(e.won);
                        *f = Fight::Won;
                    }
                }
                _ => {}
            }
        }
    }

    fn run_triggers(&mut self, player: Vec3, ev: &mut Vec<Event>) {
        let open = self.level.chapter.open();
        for (t, fired) in self.level.triggers.iter().zip(&mut self.state.fired) {
            if let Action::Checkpoint(id) = t.act
                && open
                && id != self.state.checkpoint
                && self.state.known.contains(&id)
                && t.zone.has(player)
            {
                self.state.checkpoint = id;
                ev.push(Event::Progress(id));
            }
            if *fired || !t.zone.has(player) || t.needs.is_some_and(|f| !self.state.flags.contains(&f)) {
                continue;
            }
            *fired = true;
            match t.act {
                Action::Say(k) => self.state.says.push_back(k),
                Action::Hint(k) => self.state.hints.push_back(k),
                Action::Objective(k) => self.objective = k,
                Action::Checkpoint(id) if id > self.state.checkpoint || open && id != self.state.checkpoint => {
                    self.state.known.insert(id);
                    self.state.checkpoint = id;
                    ev.push(Event::Checkpoint(id));
                    ev.push(Event::Sfx(Sfx::Checkpoint, player));
                    ev.push(Event::Burst(Burst::Magic, player + Vec3::Y, Vec3::Y));
                }
                Action::Checkpoint(_) => {}
                Action::Wake(zone) => ev.push(Event::Trigger(zone)),
            }
        }
    }

    fn collect(&mut self, player: Vec3, ev: &mut Vec<Event>) {
        for (i_index,(i, taken)) in self.level.items.iter().zip(&mut self.state.taken).enumerate() {
            if self.level.item_locks.get(&i_index).is_some_and(|f| !self.state.flags.contains(f)) {continue;}
            let body = Aabb::new(player, player + Vec3::Y * 1.6);
            let reach = if i.kind == Pickup::Gem { 0.8 } else { 1.0 };
            if *taken || body.distance(i.pos) > reach {
                continue;
            }
            *taken = true;
            ev.push(Event::Pickup(i.kind));
            let (sfx, burst) = match i.kind {
                Pickup::Gem => (Sfx::Gem, Burst::Sparkle),
                Pickup::Medkit | Pickup::Loads | Pickup::Blunderbuss => (Sfx::Gem, Burst::Heal),
                Pickup::Secret => (Sfx::Checkpoint, Burst::Sparkle),
            };
            ev.push(Event::Sfx(sfx, i.pos));
            ev.push(Event::Burst(burst, i.pos, Vec3::Y * 0.5));
            if i.kind == Pickup::Secret {
                self.state.says.push_back("say.secret");
            }
        }
    }

    fn talk(&mut self, dt: f32, ev: &mut Vec<Event>) {
        let s = &mut self.state;
        s.say_wait -= dt;
        s.hint_wait -= dt;
        if s.say_wait <= 0.0
            && let Some(k) = s.says.pop_front()
        {
            s.say_wait = reading_time(k);
            ev.push(Event::Say(k));
        }
        if s.hint_wait <= 0.0
            && let Some(k) = s.hints.pop_front()
        {
            s.hint_wait = reading_time(k);
            ev.push(Event::Hint(k));
        }
    }

    fn refresh_usables(&mut self) {
        let flags = &self.state.flags;
        for (l, angle) in self.level.levers.iter().zip(&mut self.state.levers) {
            let done = flags.contains(&l.sets) || l.runs.is_some_and(|(_, last)| flags.contains(&last));
            let ready = l.needs.is_none_or(|f| flags.contains(&f));
            if let Some(u) = self.usables.iter_mut().find(|u| u.id == l.usable) {
                u.enabled = ready && !done;
            }
            let goal = if done { 1.0 } else { 0.0 };
            *angle += (goal - *angle) * 0.12;
        }
        for u in &mut self.usables {
            match u.kind {
                UseKind::Device(d) if self.level.drum.is_some() => {
                    u.enabled = self.state.castle.ready(d, flags, self.state.bearing);
                }
                UseKind::Device(mut d) if self.level.stock.is_some() => {
                    self.state.traffic.adjust(&mut d);
                    u.kind = UseKind::Device(d);
                    u.enabled = self.state.traffic.enabled(d, flags);
                }
                UseKind::Device(d) if self.level.wards.is_some() => u.enabled = self.state.city.ready(d, u.pos, flags),
                UseKind::Device(d) if self.level.molds.is_some() => u.enabled = self.state.kiln.ready(d, flags),
                UseKind::Device(d) if self.level.chapter == crate::chapter::Chapter::Lagoon => u.enabled = self.state.tide.ready(d, flags),
                UseKind::Device(d) if self.level.loft.is_some() => {
                    u.enabled = self.state.choir.ready(d, flags);
                }
                UseKind::Device(d) if self.level.garden.is_some() => {
                    u.enabled = d.ready(flags) && self.state.rain.passage().is_none();
                }
                UseKind::Device(d) if d.prompt == super::level::orrery::CAR_BRAKE => {
                    u.pos = self.state.optics.car.switch();
                    u.enabled = d.ready(flags) && self.state.optics.car.docked();
                }
                UseKind::Device(d) if self.level.instruments.is_some() => u.enabled = self.state.optics.ready(d, flags),
                UseKind::Device(d) => u.enabled = d.ready(flags),
                UseKind::Tomb(c) => u.enabled = c.ready(flags),
                UseKind::Port(c) => u.enabled = c.ready(flags),
                UseKind::Relic => u.enabled = self.level.rules.relic.is_some_and(|f| flags.contains(&f)) && !flags.contains(&Flag::RelicTaken) && !flags.contains(&Flag::ThirdPage),
                UseKind::Seed => u.enabled = self.level.rules.seed.is_some_and(|(needs, sets)| flags.contains(&needs) && !flags.contains(&sets)),
                UseKind::Shrine => u.enabled = !self.level.rules.plates.is_some_and(|(f, _)| flags.contains(&f)),
                _ => {}
            }
        }
    }

    pub(super) fn activate(&mut self, id: u32, ev: &mut Vec<Event>) {
        let Some(u) = self.usables.iter().copied().find(|u: &Usable| u.id == id && u.enabled) else { return };
        match u.kind {
            UseKind::Lever => {
                let Some(l) = self.level.levers.iter().find(|l| l.usable == id) else { return };
                let l = *l;
                let before = self.lasting();
                self.state.flags.insert(l.sets);
                if l.sets == Flag::GardenChain {
                    self.state.bells.garden();
                }
                if let Some((secs, _)) = l.runs {
                    self.state.clocks.push((l.sets, secs));
                }
                self.keep(before, ev);
                ev.push(Event::Sfx(Sfx::Lever, u.pos));
                ev.push(Event::Rumble(0.3, 0.15));
            }
            UseKind::Shrine => {
                self.state.reset_blocks = true;
                ev.push(Event::Sfx(Sfx::Lever, u.pos));
                for b in &self.blocks {
                    ev.push(Event::Burst(Burst::Magic, b.pos, Vec3::Y));
                }
            }
            UseKind::Device(d) if self.level.stock.is_some() => {
                if self.state.traffic.use_control(d, u.pos, &mut self.state.flags, ev) {
                    ev.push(Event::Progress(self.state.checkpoint));
                }
            }
            UseKind::Device(d) if self.level.wards.is_some() => {
                if self.state.city.operate(d, u.pos, &mut self.state.flags, ev) {
                    ev.push(Event::Progress(self.state.checkpoint));
                }
            }
            UseKind::Device(d) if self.level.molds.is_some() => {
                if self.state.kiln.operate(d, u.pos, &mut self.state.flags, ev) {
                    ev.push(Event::Progress(self.state.checkpoint));
                }
            }
            UseKind::Device(d) if self.level.loft.is_some() => {
                if self.state.choir.operate(d, u.pos, &mut self.state.flags, ev) {
                    ev.push(Event::Progress(self.state.checkpoint));
                }
            }
            UseKind::Device(d) if self.level.garden.is_some() => {
                if self.state.rain.operate(d, u.pos, &mut self.state.flags, ev) {
                    ev.push(Event::Progress(self.state.checkpoint));
                }
            }
            UseKind::Device(d) if self.level.instruments.is_some() => {
                if self.state.optics.operate(d, u.pos, &mut self.state.flags, ev) {
                    ev.push(Event::Progress(self.state.checkpoint));
                }
            }
            UseKind::Device(d) if self.level.drum.is_some() => {
                if self.state.castle.control(d, u.pos, self.state.bearing, &mut self.state.flags, ev) {
                    ev.push(Event::Progress(self.state.checkpoint));
                }
            }
            UseKind::Device(d) if self.level.chapter == crate::chapter::Chapter::Lagoon => {
                if self.state.tide.operate(d, u.pos, &mut self.state.flags, ev) {
                    ev.push(Event::Progress(self.state.checkpoint));
                }
            }
            UseKind::Device(d) => {
                if d.activate(&mut self.state.flags, u.pos, ev) {
                    ev.push(Event::Progress(self.state.checkpoint));
                }
            }
            UseKind::Tomb(c) => {
                c.use_at(&mut self.state.scales, &mut self.state.flags, u.pos, ev);
                // The load can decrease without changing the checkpoint.
                ev.push(Event::Progress(self.state.checkpoint));
            }
            UseKind::Port(c) => {
                // A capstan can move a barge back one position, clearing bits.
                let before = self.state.flags.clone();
                c.pull(&mut self.state.bells, &mut self.state.flags, u.pos, ev);
                if before != self.state.flags {
                    ev.push(Event::Progress(self.state.checkpoint));
                }
            }
            UseKind::Relic if self.level.chapter == crate::chapter::Chapter::Harbour => {
                self.state.flags.insert(Flag::ThirdPage);
                self.state.bells.read();
                ev.push(Event::Progress(self.state.checkpoint));
                ev.push(Event::Say("say.harbour_page"));
                ev.push(Event::Sfx(Sfx::Relic, u.pos));
                ev.push(Event::Burst(Burst::Heal, u.pos + Vec3::Y, Vec3::Y));
            }
            UseKind::Relic => {
                self.state.flags.insert(Flag::RelicTaken);
                ev.push(Event::Sfx(Sfx::Relic, u.pos));
                ev.push(Event::Burst(Burst::Heal, u.pos + Vec3::Y * 1.4, Vec3::Y));
                if self.level.chapter == crate::chapter::Chapter::Court {
                    self.state.bloom.plant();
                } else {
                    ev.push(Event::RelicTaken);
                }
            }
            UseKind::Seed => {
                let before = self.lasting();
                self.state.flags.extend(self.level.rules.seed.map(|(_, sets)| sets));
                self.keep(before, ev);
                ev.push(Event::Sfx(Sfx::Relic, u.pos));
                ev.push(Event::Burst(Burst::Magic, u.pos + Vec3::Y * 1.4, Vec3::Y));
            }
            UseKind::Inscription(text) => ev.push(Event::Hint(text)),
            UseKind::Chest => {}
        }
        self.refresh_usables();
    }

    pub(crate) fn block_latched(&self, id: u32) -> bool {
        if let Some(&f) = self.level.block_pawls.get(id as usize) {
            return self.state.has(f) || self.level.rules.plates.is_some_and(|(all, _)| self.state.has(all));
        }
        if self.level.garden.is_some() { return self.state.has(Flag::NearStop); }
        if self.level.shoal.is_some() { return self.state.has(Flag::Diversion); }
        if self.level.instruments.is_some() { return self.state.has(Flag::TrackShoe); }
        self.level.chapter == crate::chapter::Chapter::Necropolis
            && super::level::necropolis::block_dock(id as usize).is_some_and(|(key,_)| self.state.has(key))
    }

    pub(super) fn slide_block(&mut self, id: u32, delta: Vec3, ph: &mut Physics) -> Vec3 {
        let k = id as usize;
        if self.block_latched(id) { return Vec3::ZERO; }
        let Some(me) = self.blocks.get(k).copied() else { return Vec3::ZERO };
        let mut pos = me.pos;
        for axis in [0, 2] {
            let mut next = pos;
            next[axis] += delta[axis];
            next = self.keep_in_zone(pos, next);
            for wall in &self.level.block_walls {
                next = stop_at(pos, next, axis, me.half, wall);
            }
            for (j, o) in self.blocks.iter().enumerate() {
                if j != k {
                    next = stop_at(pos, next, axis, me.half, &Aabb::around(o.pos, o.half));
                }
            }
            pos = next;
        }
        let moved = pos - me.pos;
        if moved != Vec3::ZERO {
            self.blocks[k].pos = pos;
            self.state.rest[k] = 0.0;
            ph.set_pose(me.col, pos, Quat::IDENTITY);
        }
        moved
    }

    /// Blocks live inside a union of rectangles that always leaves room for her to walk around them.
    fn keep_in_zone(&self, from: Vec3, to: Vec3) -> Vec3 {
        let flat = |z: &Aabb, p: Vec3| p.x >= z.lo.x && p.x <= z.hi.x && p.z >= z.lo.z && p.z <= z.hi.z;
        if self.level.block_zones.iter().any(|z| flat(z, to)) {
            return to;
        }
        match self.level.block_zones.iter().find(|z| flat(z, from)) {
            Some(z) => vec3(to.x.clamp(z.lo.x, z.hi.x), to.y, to.z.clamp(z.lo.z, z.hi.z)),
            None => from,
        }
    }

    fn place_blocks(&mut self, ph: &mut Physics, solved: bool) {
        for (k, b) in self.blocks.iter_mut().enumerate() {
            let home = self.level.blocks[k].home;
            let locked = solved || self.level.block_pawls.get(k).is_some_and(|f| self.state.has(*f));
            b.pos = if locked { self.level.plates[k].pos.with_y(home.y) } else { home };
            if self.level.chapter == crate::chapter::Chapter::Necropolis
                && let Some((key, dock)) = super::level::necropolis::block_dock(k)
                && self.state.has(key)
            {
                b.pos = dock.with_y(home.y);
            }
            self.state.rest[k] = 9.0;
            ph.set_pose(b.col, b.pos, Quat::IDENTITY);
        }
    }

    pub(super) fn rewind(&mut self, checkpoint: u32, ph: &mut Physics) {
        // Going back to the start from later on can only be a new game.
        if checkpoint == 0 && self.state.checkpoint > 0 {
            self.state = State::new(&self.level);
        }
        let (chapter, open) = (self.level.chapter, self.level.chapter.open());
        let s = &mut self.state;
        let respawn = s.checkpoint == checkpoint;
        s.checkpoint = checkpoint;
        (s.clocks.clear(), s.known.insert(checkpoint));
        for (d, t) in self.level.tiles.iter().zip(&mut s.tiles) {
            *t = None;
            ph.set_enabled(self.cols[d.col], true);
        }
        // Where the way is up to the player a checkpoint tells nothing about what has been done. Only a jump there stands for all of it.
        s.flags = Flag::of(chapter)
            .filter(|f| f.done_by() <= checkpoint && !(open && respawn) || (respawn && f.outlives_a_fall() && s.flags.contains(f)))
            .collect();
        if let Some(stock) = &self.level.stock {
            s.traffic.restore(&mut s.flags);
            for (i,cage) in stock.cages.iter().enumerate(){
                let pose = s.traffic.platform(cage,i);
                for col in [cage.col,cage.rails] { ph.set_pose(self.cols[col], pose, Quat::IDENTITY); }
            }
            let p = s.traffic.car(&s.flags);
            ph.set_pose(self.cols[stock.collider], p, super::level::mine::heading());
            self.usables[stock.brake as usize].pos = p + super::level::mine::brake_pos();
        }
        if let Some(d) = &self.level.drum {
            use super::level::keep;
            s.castle.restore(&s.flags);
            s.bearing = keep::bearing(&s.flags);
            d.collision(&s.castle,s.bearing, |id,p,q|ph.set_pose(self.cols[id],p,q));
            self.usables[d.wheel as usize].pos = d.control(s.bearing);
        }
        s.well_time = if self.level.shoal.is_some() {
            if s.has(Flag::AirLock) { 2. } else { 6. }
        } else if self.level.instruments.is_some() {
            if s.has(Flag::MirrorDrain) { 4. } else { 6. }
        } else if self.level.molds.is_some() {
            if s.has(Flag::SaltFlap) { 4. } else { 6. }
        } else if self.level.stock.is_some() {
            if s.has(Flag::PumpDrain) { 2. } else { 6. }
        } else if s.has(Flag::CitySeal) { 6. } else { 0. };
        s.optics.restore(&s.flags);
        s.rain.restore(&s.flags);
        s.choir.restore(&s.flags);
        s.tide.restore(&s.flags);
        if self.level.molds.is_some() { super::level::basalt::restore_casts(&mut s.flags); }
        s.kiln.reset(&s.flags);
        if self.level.wards.is_some() { s.city.reset(&s.flags); }
        s.bells.reset(&s.flags, &s.taken);
        s.bloom = Default::default();
        s.scales.reset(&s.flags);
        for fig in &self.level.figures {
            if let Some((col, p, rot)) = fig.collider(&s.scales, &s.flags, s.time) {
                ph.set_pose(self.cols[col], p, rot);
            }
        }
        for r in &self.level.rigging {
            if let Some((col, pitch)) = r.collision() {
                let (pos, rot) = r.pose(&s.bells, &s.flags, s.time);
                ph.set_pose(self.cols[col], pos, rot * pitch);
            }
        }
        for m in &self.level.movers {
            ph.set_pose(self.cols[m.col], s.platform(m), Quat::IDENTITY);
        }
        if s.revisiting_aethra {
            // The first clear proved these shortcuts and the boss fight.
            // Leave the final object usable so a return trip can still end there.
            s.flags.extend([Flag::WestSeal, Flag::EastSeal, Flag::DoorOpen, Flag::AlcoveOpen,
                Flag::PlatesHeld, Flag::PuzzleSolved, Flag::BossWon]);
        }
        (s.says.clear(), s.hints.clear());
        (s.say_wait, s.hint_wait) = (0.6, 1.2);
        self.objective = self.level.rules.objective;
        for (t, fired) in self.level.triggers.iter().zip(&mut s.fired) {
            let past = t.stage < checkpoint && !open;
            match t.act {
                Action::Say(_) | Action::Hint(_) => *fired |= past || s.revisiting_aethra,
                Action::Objective(k) => {
                    *fired = past || s.revisiting_aethra;
                    if past {
                        self.objective = k;
                    }
                }
                Action::Checkpoint(id) => *fired = if open { s.known.contains(&id) } else { id <= checkpoint },
                Action::Wake(_) => *fired = past,
            }
        }
        if self.level.stock.is_some() { self.objective = super::level::mine::objective(&s.flags); }
        if self.level.drum.is_some() { self.objective = super::level::keep::objective(&s.flags, s.checkpoint); }
        if self.level.wards.is_some() { self.objective = super::level::roots::objective(&s.flags, s.checkpoint); }
        if self.level.molds.is_some() { self.objective = super::level::basalt::objective(&s.flags, s.checkpoint); }
        if s.revisiting_aethra { self.objective = ""; }
        for (e, f) in self.level.encounters.iter().zip(&mut s.fights) {
            *f = if s.flags.contains(&e.won) { Fight::Won } else { Fight::Idle };
        }
        for (g, open) in self.level.gates.iter().zip(&mut s.gates) {
            *open = if gate_open(g, &s.flags) { 1.0 } else { 0.0 };
            ph.set_pose(self.cols[g.col], gate_pos(g, *open), Quat::IDENTITY);
        }
        for (l, a) in self.level.levers.iter().zip(&mut s.levers) {
            *a = if s.flags.contains(&l.sets) { 1.0 } else { 0.0 };
        }
        let solved = self.level.rules.plates.is_some_and(|(f, _)| s.has(f));
        for (i, p) in s.plates.iter_mut().enumerate() {
            *p = solved || self.level.block_pawls.get(i).is_some_and(|f| s.flags.contains(f));
        }
        self.sync_apparatus(ph);
        self.place_blocks(ph, solved);
        self.refresh_usables();
        if let Some(c) = self.checkpoints.iter().find(|c| c.id == checkpoint) {
            self.env = sky::environment(chapter, c.pos);
        }
    }
}

fn flat_distance(a: Vec3, b: Vec3) -> f32 {
    vec2(a.x - b.x, a.z - b.z).length()
}

/// Shortens a move along `axis` so that a box of size `half` does not enter `wall`.
fn stop_at(from: Vec3, to: Vec3, axis: usize, half: Vec3, wall: &Aabb) -> Vec3 {
    let (lo, hi) = (wall.lo - half, wall.hi + half);
    let other = 2 - axis;
    let clear = to[other] <= lo[other] || to[other] >= hi[other] || to.y >= hi.y || to.y <= lo.y;
    if clear || to[axis] <= lo[axis] || to[axis] >= hi[axis] {
        return to;
    }
    let mut out = to;
    out[axis] = if from[axis] <= lo[axis] {
        lo[axis]
    } else if from[axis] >= hi[axis] {
        hi[axis]
    } else {
        from[axis]
    };
    out
}
