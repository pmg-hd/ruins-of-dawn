//! Everything that changes while playing: doors, platforms, plates, blocks, fights, triggers and pickups.
use super::{
    Usable, UseKind, World,
    level::{
        build::{Aabb, Action, Flag, Gate, Level, Mover, Power},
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
    pub checkpoint: u32,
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
/// Ping-pong with a pause at both ends.
pub fn mover_pos(m: &Mover, time: f32) -> Vec3 {
    let t = ((time / m.period + m.phase) * TAU).cos();
    let k = (0.5 - t * 0.62).clamp(0.0, 1.0);
    m.a.lerp(m.b, k * k * (3.0 - 2.0 * k))
}

impl State {
    pub fn new(level: &Level) -> Self {
        Self {
            gates: vec![0.0; level.gates.len()],
            levers: vec![0.0; level.levers.len()],
            plates: vec![false; level.plates.len()],
            taken: vec![false; level.items.len()],
            fired: vec![false; level.triggers.len()],
            fights: vec![Fight::Idle; level.encounters.len()],
            rest: vec![9.0; level.blocks.len()],
            ..Default::default()
        }
    }
    pub fn has(&self, f: Flag) -> bool {
        self.flags.contains(&f)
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
    pub(super) fn tick(&mut self, dt: f32, ph: &mut Physics, player: Vec3, alive: usize, ev: &mut Vec<Event>) {
        self.state.time += dt;
        self.move_platforms(ph);
        self.move_gates(dt, ph, ev);
        self.settle_blocks(dt, ph);
        self.press_plates(player, ev);
        self.run_fights(dt, player, alive, ev);
        if self.state.has(Flag::WestSeal) && self.state.has(Flag::EastSeal) {
            self.state.flags.insert(Flag::DoorOpen);
        }
        self.run_triggers(player, ev);
        self.collect(player, ev);
        self.talk(dt, ev);
        self.refresh_usables();
        let goal = sky::environment(player);
        self.env = sky::blend(&self.env, &goal, 1.0 - (-dt * 2.2).exp());
        self.wind = sky::wind(player, self.state.time);
    }

    fn move_platforms(&mut self, ph: &mut Physics) {
        for m in &self.level.movers {
            ph.set_pose(self.cols[m.col], mover_pos(m, self.state.time), Quat::IDENTITY);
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
        for (p, down) in self.level.plates.iter().zip(&mut self.state.plates) {
            let block = self.blocks.iter().any(|b| flat_distance(p.pos, b.pos) < ON_PLATE);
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
        if held == self.level.plates.len() {
            self.state.flags.insert(Flag::PlatesHeld);
        } else if !self.state.has(Flag::PuzzleSolved) {
            self.state.flags.remove(&Flag::PlatesHeld);
        }
    }

    fn run_fights(&mut self, dt: f32, player: Vec3, alive: usize, ev: &mut Vec<Event>) {
        /// Time for a wave to appear before counting the survivors.
        const WARM_UP: f32 = 1.5;
        for (e, f) in self.level.encounters.iter().zip(&mut self.state.fights) {
            match f {
                Fight::Idle if e.zone.has(player) => {
                    ev.push(Event::Trigger(e.waves[0]));
                    self.state.flags.extend(e.seals);
                    *f = Fight::Wave(0, 0.0);
                }
                Fight::Wave(k, t) => {
                    *t += dt;
                    if *t < WARM_UP || alive > 0 {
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
        for (t, fired) in self.level.triggers.iter().zip(&mut self.state.fired) {
            if *fired || !t.zone.has(player) || t.needs.is_some_and(|f| !self.state.flags.contains(&f)) {
                continue;
            }
            *fired = true;
            match t.act {
                Action::Say(k) => self.state.says.push_back(k),
                Action::Hint(k) => self.state.hints.push_back(k),
                Action::Objective(k) => self.objective = k,
                Action::Checkpoint(id) if id > self.state.checkpoint => {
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
        for (i, taken) in self.level.items.iter().zip(&mut self.state.taken) {
            let body = Aabb::new(player, player + Vec3::Y * 1.6);
            let reach = if i.kind == Pickup::Gem { 0.8 } else { 1.0 };
            if *taken || body.distance(i.pos) > reach {
                continue;
            }
            *taken = true;
            ev.push(Event::Pickup(i.kind));
            let (sfx, burst) = match i.kind {
                Pickup::Gem => (Sfx::Gem, Burst::Sparkle),
                Pickup::Medkit => (Sfx::Gem, Burst::Heal),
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
            let done = flags.contains(&l.sets);
            let ready = l.needs.is_none_or(|f| flags.contains(&f));
            if let Some(u) = self.usables.iter_mut().find(|u| u.id == l.usable) {
                u.enabled = ready && !done;
            }
            let goal = if done { 1.0 } else { 0.0 };
            *angle += (goal - *angle) * 0.12;
        }
        for u in &mut self.usables {
            match u.kind {
                UseKind::Relic => u.enabled = flags.contains(&Flag::BossWon) && !flags.contains(&Flag::RelicTaken),
                UseKind::Shrine => u.enabled = !flags.contains(&Flag::PlatesHeld),
                _ => {}
            }
        }
    }

    pub(super) fn activate(&mut self, id: u32, ev: &mut Vec<Event>) {
        let Some(u) = self.usables.iter().copied().find(|u: &Usable| u.id == id && u.enabled) else { return };
        match u.kind {
            UseKind::Lever => {
                let Some(l) = self.level.levers.iter().find(|l| l.usable == id) else { return };
                self.state.flags.insert(l.sets);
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
            UseKind::Relic => {
                self.state.flags.insert(Flag::RelicTaken);
                ev.push(Event::Sfx(Sfx::Relic, u.pos));
                ev.push(Event::Burst(Burst::Heal, u.pos + Vec3::Y * 1.4, Vec3::Y));
                ev.push(Event::RelicTaken);
            }
            UseKind::Chest => {}
        }
        self.refresh_usables();
    }

    pub(super) fn slide_block(&mut self, id: u32, delta: Vec3, ph: &mut Physics) -> Vec3 {
        let k = id as usize;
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
            b.pos = if solved { self.level.plates[k].pos.with_y(home.y) } else { home };
            self.state.rest[k] = 9.0;
            ph.set_pose(b.col, b.pos, Quat::IDENTITY);
        }
    }

    pub(super) fn rewind(&mut self, checkpoint: u32, ph: &mut Physics) {
        // Going back to the start from later on can only be a new game.
        if checkpoint == 0 && self.state.checkpoint > 0 {
            self.state = State::new(&self.level);
        }
        let s = &mut self.state;
        let respawn = s.checkpoint == checkpoint;
        s.checkpoint = checkpoint;
        s.flags = Flag::ALL.into_iter().filter(|f| f.done_by() <= checkpoint || (respawn && f.outlives_a_fall() && s.flags.contains(f))).collect();
        (s.says.clear(), s.hints.clear());
        (s.say_wait, s.hint_wait) = (0.6, 1.2);
        self.objective = "objective.cross_cliffs";
        for (t, fired) in self.level.triggers.iter().zip(&mut s.fired) {
            let past = t.stage < checkpoint;
            match t.act {
                Action::Say(_) | Action::Hint(_) => *fired |= past,
                Action::Objective(k) => {
                    *fired = past;
                    if past {
                        self.objective = k;
                    }
                }
                Action::Checkpoint(id) => *fired = id <= checkpoint,
                Action::Wake(_) => *fired = past,
            }
        }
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
        let solved = s.has(Flag::PlatesHeld);
        s.plates.iter_mut().for_each(|p| *p = solved);
        self.place_blocks(ph, solved);
        self.refresh_usables();
        if let Some(c) = self.checkpoints.iter().find(|c| c.id == checkpoint) {
            self.env = sky::environment(c.pos);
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
