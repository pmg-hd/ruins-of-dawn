//! Fists and feet: chains of blows that flow from one opponent to the next. `moves` holds what each blow is; here is when she throws it, at
//! whom, and how she gets there.
use super::{moves::*, *};
use crate::player::{CROUCH_HEIGHT, HEIGHT, RADIUS};
use std::f32::consts::PI;

/// Seconds without a hit until the counter is lost.
pub const CHAIN_TIME: f32 = 2.0;
/// Hits without being hit that earn the finisher.
pub const EARNED: u16 = 10;
/// A press a little early still counts.
const EARLY: f32 = 0.22;
/// Both buttons within this time are one press.
const TOGETHER: f32 = 0.11;
/// Waiting this long after a link, and not longer, makes the next one a heavy blow.
const PAUSE: std::ops::Range<f32> = 0.36..1.0;

/// How far from the surface of an enemy she still goes for it unasked.
const STEP_IN: f32 = 3.4;
/// The same with a push of the stick or with the counter running, and how much each hit adds to it.
const LEAP: f32 = 5.4;
const LEAP_MORE: f32 = 0.14;
const LEAP_MOST: f32 = 7.2;
/// Up to here a step is enough. Beyond it she leaps.
const STEP: f32 = 1.15;
/// The longest step that a blow on the ground takes.
const LUNGE: f32 = 2.2;
/// Whoever has his middle this close to her floor is hit there, and not at the height of his chest.
const FLAT: f32 = 0.6;
/// A heavy blow on somebody who lies there anyway does less.
const PINNED: f32 = 0.6;
/// Seconds until a heavy blow lands. Whoever is up again by then is not worth it.
const HEAVY: f32 = 0.35;
/// Metres that somebody on his feet may be farther away and still goes first.
const UPRIGHT: f32 = 1.8;
/// What a blow is worth that meets somebody on the end of her rope.
const WORTH: f32 = 1.5;
/// Room between the two bodies when a blow lands.
pub(super) const ROOM: f32 = 0.75;
/// Within this the step of a blow is sure to connect; the second value applies while `near` is already on, so that it does not flicker.
const HANDY: [f32; 2] = [2.4, 2.7];
/// Fastest way across a gap, metres per second.
const RUSH: f32 = 15.0;

#[derive(Clone, Copy, Debug)]
pub(super) struct Melee {
    pub mv: Move,
    pub t: f32,
    /// Contacts so far.
    pub beat: usize,
    /// What comes next. A press during an approach is its blow.
    queued: Option<Limb>,
    /// Direction of the blow. Her body may be turned from it, see `Move::turned`.
    pub yaw: f32,
    target: Option<u32>,
    pace: f32,
    /// How much more than usual it hurts.
    worth: f32,
}
impl Melee {
    /// Late enough for the next link. What only brings her there has to end first.
    pub fn may_be_followed(&self) -> bool {
        self.t >= self.mv.blow().chain && !self.mv.approaches()
    }
}

/// What she may run into on her way.
#[derive(Clone, Copy, Debug)]
pub struct Peril {
    pub lo: Vec3,
    pub hi: Vec3,
}

/// State of the chain.
#[derive(Default)]
pub(super) struct Flow {
    pub now: Option<Melee>,
    trail: Trail,
    /// Who is on the floor long enough for a blow from above.
    lying: Vec<u32>,
    /// Seconds since the last link could have been followed.
    idle: f32,
    /// Seconds since each button was pressed.
    pressed: [f32; 2],
    buffer: f32,
    limb: Option<Limb>,
    pub swept: Vec<u32>,
    /// Hits towards the finisher.
    earned: u16,
    mirrored: bool,
    /// Where the weapon that she turned aside came from, as an angle from her front.
    side: f32,
    /// Seconds since a blow landed.
    landed: f32,
    fought: bool,
    diving: bool,
}

impl Combat {
    pub(super) fn lose_count(&mut self) {
        (self.chain, self.flow.earned) = (0, 0);
    }
    pub(super) fn quiet_blows(&mut self) {
        self.flow = Flow { landed: 9.0, ..Default::default() };
        (self.chain, self.chain_time) = (0, 0.0);
    }
    /// The counter has earned her the blow with both buttons.
    pub fn finisher(&self) -> bool {
        self.flow.earned >= EARNED && self.chain > 0
    }
    /// How close she is to it, 0..1.
    pub fn earned(&self) -> f32 {
        f32::from(self.flow.earned.min(EARNED)) / f32::from(EARNED)
    }
    /// Halfway through something that leaves the ground: nobody stands in her way.
    pub(super) fn leaping(&self) -> bool {
        self.flow.now.is_some_and(|m| m.mv.leaps() && m.t < m.mv.blow().contact().min(m.mv.blow().chain) || m.mv == Move::Tempest || m.mv == Move::Flash)
    }
    /// She fires between two blows.
    pub(super) fn point_blank(&self) -> bool {
        self.flow.now.is_some_and(|m| m.mv == Move::PointBlank && m.t < 0.42)
    }
    /// Whoever that blow was meant for.
    pub(super) fn focus_of_blow(&self) -> Option<u32> {
        self.flow.now.and_then(|m| m.target)
    }

    /// Enemies and what hangs in the yard to practise on.
    fn rivals(&self, e: &Enemies) -> Vec<Target> {
        let mut all = e.targets();
        all.extend_from_slice(&self.props);
        all
    }

    /// Direction is sampled again at each link, so a second opponent can be picked mid-combo without moving the camera.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn strike(&mut self, dt: f32, i: &Input, p: &mut Player, cam: &Camera, e: &Enemies, ph: &Physics, ev: &mut Vec<Event>) {
        use MoveState::*;
        let (wish, pushed) = wish(i, p, cam);
        let all = self.rivals(e);
        self.flow.lying = e.floored(HEAVY).collect();
        let on_foot = matches!(p.state, Ground | Land | Melee | Guard | Slide | Cover);
        let reach = if self.chain > 0 { self.range() } else { HANDY[self.near as usize] };
        self.near = on_foot && self.choose_target(p, wish, pushed, &all, ph, reach).is_some();
        self.teach(on_foot, p, e, ph, ev);
        self.watch_the_end(p, e, ev);
        self.press(dt, i);
        let close = all.iter().filter(|t| !t.boss && flat(t.pos - p.pos).length() < 6.5).count();
        p.crowd += (((close as f32 - 1.0) / 4.0).clamp(0.0, 1.0) - p.crowd) * (1.0 - (-dt * 2.5).exp());

        if p.state != Melee { self.flow.now = None }
        if self.flow.diving && p.state != AirKick {
            self.flow.diving = false;
            if p.on_ground() && matches!(p.state, Land | Ground | HardLand) && p.hp > 0.0 {
                return self.begin(Move::Crash, "P", p.yaw, None, 0.0, p, ev);
            }
        }
        if let Some(m) = self.flow.now {
            p.lease = 0.1;
            return self.go_on(m, dt, i, (wish, pushed), p, &all, e, ph, ev);
        }
        self.flow.idle += dt;
        if !matches!(p.state, Slide | AirKick) { self.flow.swept.clear(); }
        if matches!(p.state, Slide | AirKick) {
            let mv = if p.state == Slide { Move::Slide } else if self.flow.diving { Move::Dive } else { Move::Flying };
            let b = mv.blow();
            if mv == Move::Dive && p.t > 0.10 { p.vel.y -= 26.0 * dt }
            // A moving heel may cross several enemies, but never damages one twice.
            if (b.contact()..b.end).contains(&p.t) {
                if p.t - dt < b.contact() { ev.push(Event::Sfx(Sfx::MeleeSwing, p.chest())); }
                self.connect(mv, p.yaw, None, p, &all, ph, ev);
            }
            if self.flow.buffer > 0.0 { self.flow.buffer = self.flow.buffer.max(0.2); }
        }
        if self.flow.buffer <= 0.0 || i.guard.pressed || i.jump.pressed || i.slide.pressed || i.dodge.pressed { return }
        let Some(limb) = self.flow.limb else { return };
        if p.can_air_kick() {
            let dir = self.choose_target(p, wish, pushed, &all, ph, STEP_IN).map_or(wish, |t| flat(t.pos - p.pos).normalize_or(wish));
            self.flow.swept.clear();
            self.flow.buffer = 0.0;
            self.flow.diving = limb == Limb::Fist;
            p.anim.combo = if self.flow.diving { Move::Dive } else { Move::Flying } as u8;
            p.air_kick(dir);
        } else if p.can_strike() || (p.state == Slide && p.t >= 0.24 && p.on_ground()) || (p.state == Dodge && p.t >= 0.26 && p.on_ground()) {
            if p.crouching && !ph.capsule_free(p.pos, RADIUS * 0.9, HEIGHT) { return }
            p.crouching = false;
            let before = p.state;
            self.link(limb, before, (wish, pushed), i, p, &all, e, ph, ev);
        }
    }

    /// Remembers what was pressed, and when.
    fn press(&mut self, dt: f32, i: &Input) {
        self.flow.pressed.iter_mut().for_each(|t| *t += dt);
        self.flow.buffer = (self.flow.buffer - dt).max(0.0);
        self.flow.landed += dt;
        if self.burst > 0.0 || i.aim.held && self.focus >= 1.0 { return }
        for (k, b, limb) in [(0, i.melee, Limb::Fist), (1, i.kick, Limb::Foot)] {
            if b.pressed {
                self.flow.pressed[k] = 0.0;
                (self.flow.buffer, self.flow.limb) = (EARLY, Some(limb));
            }
        }
    }
    fn both(&self) -> bool {
        self.finisher() && self.flow.pressed.iter().all(|t| *t < TOGETHER)
    }

    /// The last one of a fight goes down slowly.
    fn watch_the_end(&mut self, p: &Player, e: &Enemies, ev: &mut Vec<Event>) {
        let fighting = e.in_combat();
        if self.flow.fought && !fighting && self.flow.landed < 0.12 && p.hp > 0.0 {
            ev.extend([Event::SlowMo(0.55), Event::Shake(0.12), Event::Rumble(0.5, 0.3)]);
        }
        self.flow.fought = fighting;
    }

    fn range(&self) -> f32 {
        (LEAP + LEAP_MORE * f32::from(self.chain.min(20))).min(LEAP_MOST)
    }
    fn pace(&self) -> f32 {
        1.0 + 0.016 * f32::from(self.chain.saturating_sub(3).min(13))
    }

    #[allow(clippy::too_many_arguments)]
    fn go_on(&mut self, mut m: Melee, dt: f32, i: &Input, (wish, pushed): (Vec3, bool), p: &mut Player, all: &[Target], e: &Enemies, ph: &Physics, ev: &mut Vec<Event>) {
        let b = m.mv.blow();
        m.t += dt * m.pace;
        if self.flow.buffer > 0.0 {
            m.queued = self.flow.limb;
            self.flow.buffer = 0.0;
        }
        // She follows whoever she has chosen until the blow lands.
        let to = m.target.and_then(|id| all.iter().find(|t| t.id == id)).map(|t| (flat(t.pos - p.pos), t.radius));
        let contact = if m.mv.approaches() { b.chain } else { b.contact() };
        if let Some((d, r)) = to.filter(|_| m.t < contact) {
            m.yaw = dir_yaw(d.normalize_or(yaw_dir(m.yaw)));
            if m.mv.leaps() {
                let gap = (d.length() - r - ROOM).max(0.0);
                let speed = (gap / (contact - m.t).max(dt)).min(RUSH) * f32::from(u8::from(m.t > 0.04));
                let way = yaw_dir(m.yaw);
                let free = way_ahead(p, way, (speed * dt + RADIUS).min(gap + 0.01), &self.perils, ph);
                p.vel = way * if free + 0.02 >= (speed * dt + RADIUS).min(gap) { speed * m.pace } else { 0.0 };
            }
        } else if m.mv.leaps() && m.t >= contact {
            p.vel *= 0.72;
        }
        if m.mv == Move::Flash && m.t > b.contact() && m.t < 0.66 {
            let back = -yaw_dir(m.yaw);
            p.vel = back * if way_ahead(p, back, 0.6, &self.perils, ph) >= 0.55 { 2.6 } else { 0.0 };
        }
        if m.mv == Move::Tempest { p.invulnerable = p.invulnerable.max(0.1) }
        let rate = if m.mv.turned() == 0.0 { 16.0 } else { 20.0 };
        p.yaw = turn_towards(p.yaw, m.yaw + m.mv.turned(), rate * dt);
        while m.beat < b.beats.len() && m.t >= b.beats[m.beat] {
            m.beat += 1;
            if m.mv == Move::PointBlank {
                self.shoot_close(m.beat, m.target, p, e, ph, ev);
            } else {
                if m.beat > 1 { self.flow.swept.clear() }
                self.connect(m.mv, m.yaw, m.target, p, all, ph, ev);
                if m.beat < b.beats.len() { ev.push(Event::Sfx(Sfx::MeleeSwing, p.chest())) }
            }
        }
        self.flow.now = Some(m);
        if self.both() && p.on_ground() && m.mv != Move::Tempest && (m.beat > 0 || m.t < 0.16) {
            return self.finish(wish, p, ev);
        }
        let late = m.t >= b.chain;
        // A shot fits in after any blow that has landed.
        if i.fire.pressed && (!i.aim.held || i.device == Device::Touch) && m.beat > 0 && m.t >= b.chain * 0.8 && m.mv != Move::PointBlank && !self.overheated && p.on_ground() {
            let target = m.target.filter(|id| all.iter().any(|t| t.id == *id)).or_else(|| self.choose_target(p, wish, pushed, all, ph, STEP_IN).map(|t| t.id));
            if let Some(t) = target.and_then(|id| all.iter().find(|t| t.id == id)) {
                let yaw = dir_yaw(flat(t.pos - p.pos));
                return self.begin(Move::PointBlank, self.flow.trail, yaw, target, 0.0, p, ev);
            }
        }
        if let Some(limb) = m.queued.filter(|_| late && p.on_ground()) {
            self.link(limb, p.state, (wish, pushed), i, p, all, e, ph, ev);
        } else if m.t >= b.end || m.mv.approaches() && late {
            self.flow.now = None;
            self.flow.idle = (b.end - b.chain) / m.pace;
            p.state = if p.on_ground() { MoveState::Ground } else { MoveState::Fall };
        }
    }

    /// The next blow: whom it is for, how she gets there, and which one it is.
    #[allow(clippy::too_many_arguments)]
    fn link(&mut self, limb: Limb, before: MoveState, (wish, pushed): (Vec3, bool), i: &Input, p: &mut Player, all: &[Target], e: &Enemies, ph: &Physics, ev: &mut Vec<Event>) {
        if self.both() { return self.finish(wish, p, ev) }
        let arrived = self.flow.now.filter(|m| m.mv.approaches());
        let answer = self.counter > 0.0;
        // A neutral counter returns to the attacker even after recoil. Giving a direction lets the player choose a different threat.
        let parried = self.parried.filter(|_| i.mv.length() <= 0.3 && answer);
        let held = arrived.and_then(|m| m.target).or(parried);
        let reach = if pushed || self.chain > 0 { self.range() } else { STEP_IN };
        let target = held.and_then(|id| all.iter().find(|t| t.id == id).copied()).or_else(|| self.choose_target(p, wish, pushed, all, ph, reach));
        (self.counter, self.parried) = (0.0, None);
        let Some(t) = target else {
            // Into the air, where nobody is.
            let (mv, trail) = follow(self.flow.trail_for(before), limb);
            let free = way_ahead(p, wish, 0.35 + RADIUS, &self.perils, ph) - RADIUS;
            return self.begin(mv, trail, dir_yaw(wish), None, free.clamp(0.0, 0.35), p, ev);
        };
        let d = flat(t.pos - p.pos);
        let dir = d.normalize_or(wish);
        let gap = (d.length() - t.radius - ROOM).max(0.0);
        if gap < STEP && self.grab.caught(t.id) { return self.meet_him(limb, t.id, dir_yaw(dir), gap, p, ev) }
        let turn = angle_diff(p.yaw, dir_yaw(dir));
        let (yaw, behind) = (dir_yaw(dir), turn.abs() > 2.1);
        if answer && gap < STEP {
            let side = if self.flow.side != 0.0 { self.flow.side.abs() } else { turn.abs() };
            let mv = match (limb, side) {
                (Limb::Fist, s) if s < 0.9 => Move::Counter,
                (Limb::Foot, s) if s < 0.9 => Move::Thrust,
                (Limb::Fist, s) if s < 2.1 => Move::Elbow,
                (Limb::Foot, s) if s < 2.1 => Move::Round,
                (Limb::Fist, _) => Move::BackFist,
                _ if behind => Move::Mule,
                _ => Move::Thrust,
            };
            self.flow.side = 0.0;
            return self.begin(mv, opened(limb), yaw, Some(t.id), gap, p, ev);
        }
        self.flow.side = 0.0;
        let floored = self.flow.lying.contains(&t.id);
        // A leap at somebody on the floor would end over him, so a long step has to do.
        let near = if floored { LUNGE } else { STEP };
        if gap > near && arrived.is_none() {
            let free = way_ahead(p, dir, gap + RADIUS, &self.perils, ph) - RADIUS;
            if free + 0.1 >= gap {
                let guarded = e.shielded(t.id, dir);
                let mv = match limb {
                    _ if turn.abs() > 2.1 && gap < 4.2 => Move::Roll,
                    _ if turn.abs() > 0.95 && gap < 4.2 => if turn > 0.0 { Move::WheelLeft } else { Move::WheelRight },
                    Limb::Foot if guarded && gap < 4.6 => Move::Under,
                    Limb::Fist => Move::LeapPunch,
                    Limb::Foot => Move::LeapKick,
                };
                let trail = if mv.approaches() { self.flow.trail_for(before) } else { opened(limb) };
                self.begin(mv, trail, yaw, Some(t.id), 0.0, p, ev);
                if mv.approaches() && let Some(m) = &mut self.flow.now {
                    m.queued = Some(limb);
                }
                return;
            }
        }
        let free = way_ahead(p, dir, gap.min(LUNGE) + RADIUS, &self.perils, ph) - RADIUS;
        let gap = gap.min(free.max(0.0)).min(LUNGE);
        let heavy = floored || PAUSE.contains(&self.flow.idle) && !self.flow.trail.is_empty() && self.chain_time > 0.0 && before == MoveState::Ground;
        let (mv, trail) = match limb {
            Limb::Fist if heavy => (Move::Hammer, ""),
            Limb::Foot if heavy => (Move::Axe, ""),
            // Out of a dodge or a slide she comes up with what she has.
            Limb::Fist if before == MoveState::Dodge => (Move::Elbow, "P"),
            Limb::Foot if before == MoveState::Dodge => (Move::Sweep, ""),
            Limb::Fist if before == MoveState::Slide => (Move::Uppercut, ""),
            Limb::Foot if behind => (Move::Mule, "K"),
            Limb::Fist if behind => (Move::BackFist, ""),
            _ => follow(self.flow.trail_for(before), limb),
        };
        self.begin(mv, trail, yaw, Some(t.id), gap, p, ev);
    }

    /// The one whom the hook has brought over runs into her fist and goes up, or into her heel and flies off again.
    pub(super) fn meet_him(&mut self, limb: Limb, id: u32, yaw: f32, gap: f32, p: &mut Player, ev: &mut Vec<Event>) {
        let mv = if limb == Limb::Fist { Move::Uppercut } else { Move::Thrust };
        self.begin(mv, "", yaw, Some(id), gap, p, ev);
        if let Some(m) = &mut self.flow.now { m.worth = WORTH }
    }
    /// The pull is a link like any other.
    pub(super) fn count_link(&mut self, ev: &mut Vec<Event>) {
        self.chain = self.chain.saturating_add(1);
        self.flow.earned = self.flow.earned.saturating_add(1);
        (self.chain_time, self.flow.landed, self.flow.idle) = (CHAIN_TIME, 0.0, 0.0);
        self.gain_focus(0.035, ev);
    }
    /// The time of the counter stands still for this step.
    pub(super) fn hold_count(&mut self, dt: f32) {
        if self.chain > 0 { self.chain_time += dt }
    }

    fn finish(&mut self, wish: Vec3, p: &mut Player, ev: &mut Vec<Event>) {
        self.flow.earned = 0;
        self.begin(Move::Tempest, "", dir_yaw(wish), None, 0.0, p, ev);
        ev.extend([Event::SlowMo(0.45), Event::Burst(Burst::Magic, p.chest(), Vec3::Y), Event::Sfx(Sfx::Gem, p.chest()), Event::Rumble(0.5, 0.2)]);
    }

    #[allow(clippy::too_many_arguments)]
    fn begin(&mut self, mv: Move, trail: Trail, yaw: f32, target: Option<u32>, gap: f32, p: &mut Player, ev: &mut Vec<Event>) {
        // The same again comes from the other side.
        let again = self.flow.now.is_some_and(|m| m.mv == mv) && !self.flow.mirrored;
        self.flow.mirrored = again;
        (self.flow.trail, self.flow.idle, self.flow.buffer) = (trail, 0.0, 0.0);
        self.flow.pressed = self.flow.pressed.map(|t| t.max(0.0));
        self.flow.swept.clear();
        p.state = MoveState::Melee;
        p.anim.combo = mv as u8 | if again { MIRROR } else { 0 };
        p.anim.pace = self.pace();
        p.lease = 0.1;
        // Steps in just enough to connect. The player brakes at 14 m/s2, hence the root.
        p.vel = yaw_dir(yaw) * (28.0 * gap).sqrt();
        self.flow.now = Some(Melee { mv, t: 0.0, beat: 0, queued: None, yaw, target, pace: p.anim.pace, worth: 1.0 });
        ev.push(Event::Sfx(if mv.approaches() { Sfx::Dodge } else { Sfx::MeleeSwing }, p.chest()));
    }

    /// Non-hostile practice props use the same contact frame, reach and arc
    /// as the live combo. A buffered button or a missed swing has no impact.
    pub(crate) fn contact(&self, at: Vec3, half: f32) -> Option<Vec3> {
        let hit = self.crescents.last().filter(|c| c.t == 0.0)?;
        let b = hit.mv.blow();
        let delta = at - hit.center;
        let front = yaw_dir(hit.yaw);
        let near = delta.y.abs() < 0.846 && flat(delta).length() - half < b.reach;
        (near && angle_diff(hit.yaw, dir_yaw(flat(delta))).abs() < b.arc).then_some(front * (1.28 + b.damage * 0.027))
    }

    #[allow(clippy::too_many_arguments)]
    fn connect(&mut self, mv: Move, yaw: f32, target: Option<u32>, p: &Player, all: &[Target], ph: &Physics, ev: &mut Vec<Event>) {
        let b = mv.blow();
        let worth = self.flow.now.map_or(1.0, |m| m.worth);
        let center = p.pos + Vec3::Y * b.height;
        let fresh = !mv.sweeping() || (p.t - b.contact()) < crate::game::STEP;
        if fresh { self.crescents.push(Crescent { center, yaw, mv, t: 0.0 }) }
        let front = yaw_dir(yaw);
        let away = |t: &Target| flat(t.pos - p.pos);
        let level = |t: &Target| if mv.sweeping() { (center.y - t.pos.y).abs() < 0.78 + t.radius } else { level_with(p, t) };
        let mut reached: Vec<(f32, bool, Target)> = all.iter().filter(|t| level(t) && !self.flow.swept.contains(&t.id)).filter_map(|t| {
            let (d, gap) = (away(t), away(t).length() - t.radius);
            let direct = gap < b.reach && angle_diff(yaw, dir_yaw(d)).abs() < b.arc;
            (direct || gap + t.radius < b.ring).then(|| (if target == Some(t.id) { -1.0 } else { gap }, direct, *t))
        }).filter(|(_, _, t)| visible(ph, center.with_y(center.y.max(p.pos.y + 0.5)), t.pos)).collect();
        reached.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.2.id.cmp(&b.2.id)));
        if !b.wide { reached.truncate(1) }
        let (mut hits, mut live) = (0, false);
        for (_, direct, t) in reached {
            if mv.sweeping() { self.flow.swept.push(t.id) }
            hits += 1;
            let dir = away(&t).normalize_or(front);
            let low = !t.boss && (0.0..FLAT).contains(&(t.pos.y - p.pos.y));
            let at = (t.pos - dir * t.radius * 0.8).with_y(center.y.clamp(t.pos.y - t.radius, t.pos.y + t.radius * if low { 0.3 } else { 1.0 }));
            ev.push(Event::Burst(Burst::Slash, at, front));
            if self.props.iter().any(|o| o.id == t.id) { continue }
            live = true;
            let (how, amount) = if direct { (b.how, b.damage) } else { (Strike::Legs, b.damage * 0.45) };
            let amount = if low && how == Strike::Slam { amount * PINNED } else { amount } * worth;
            ev.push(Event::Struck(t.id, how));
            ev.push(Event::HitEnemy { id: t.id, amount, at, dir });
        }
        if b.how == Strike::Slam && fresh {
            ev.extend([Event::Burst(Burst::Dust, p.pos + front * 0.7, Vec3::Y), Event::Sfx(Sfx::HardLand, p.pos + front * 0.7), Event::Shake(0.16)]);
        }
        if hits > 0 {
            self.flow.landed = 0.0;
            self.grab.note(mv);
            self.chain = self.chain.saturating_add(hits);
            self.flow.earned = self.flow.earned.saturating_add(hits);
            self.chain_time = CHAIN_TIME;
            let heavy = b.heavy();
            ev.extend([Event::HitStop(if heavy { 0.085 } else { 0.035 }), Event::Shake(if heavy { 0.24 } else { 0.08 })]);
            // What hangs in the yard has a sound of its own.
            if live { ev.extend([Event::Sfx(Sfx::MeleeHit, center + front), Event::Rumble(if heavy { 0.6 } else { 0.3 }, 0.1)]) }
            // An ending falls like a sack.
            if heavy && live && b.how != Strike::Slam { ev.push(Event::Sfx(Sfx::HardLand, center + front)) }
            self.gain_focus(if heavy { 0.06 } else { 0.035 }, ev);
        }
    }

    /// One of the two shots of `Move::PointBlank`, or a whole load of the blunderbuss.
    fn shoot_close(&mut self, beat: usize, target: Option<u32>, p: &mut Player, e: &Enemies, ph: &Physics, ev: &mut Vec<Event>) {
        let Some(t) = target.and_then(|id| e.targets().into_iter().find(|t| t.id == id)) else { return };
        if self.long(p) && p.arms.loads > 0 {
            if beat == 1 { self.blast(t.pos, p, e, ph, ev) }
        } else if p.arms.weapon == Weapon::Pistols || p.arms.loads == 0 {
            self.next_shot = 0.0;
            self.fire_pistol(t.pos, 2.0, p, e, ph, ev);
        }
        self.chain = self.chain.saturating_add(1);
        self.flow.earned = self.flow.earned.saturating_add(1);
        (self.chain_time, self.flow.landed) = (CHAIN_TIME, 0.0);
        ev.push(Event::HitStop(0.04));
    }

    // ---------- Turning a weapon aside ----------

    /// A guard raised in time meets a weapon from any side: she turns into it.
    pub(super) fn meet(&mut self, i: &Input, p: &mut Player, e: &Enemies, ph: &Physics) {
        if p.state == MoveState::Guard && self.met.is_some() { p.yaw = turn_towards(p.yaw, self.met_yaw, 18.0 * crate::game::STEP) }
        if !i.guard.pressed { return }
        let Some((id, pos)) = e.threat(ph) else { return };
        let side = angle_diff(p.yaw, dir_yaw(flat(pos - p.pos)));
        (self.met, self.met_t, self.met_yaw) = (Some(id), 0.6, dir_yaw(flat(pos - p.pos)));
        self.flow.side = side;
    }
    /// The attack that she is turned to, wherever her shoulders are by now.
    pub(super) fn meets(&self, p: &Player, id: u32) -> bool {
        p.state == MoveState::Guard && p.agility.parrying() && self.met == Some(id)
    }

    // ---------- Whom ----------

    /// Favour the direction of the stick, then the shortest way.
    fn choose_target(&self, p: &Player, wish: Vec3, pushed: bool, all: &[Target], ph: &Physics, reach: f32) -> Option<Target> {
        let away = |t: &Target| flat(t.pos - p.pos);
        let flowing = self.chain > 0;
        // A push says where to. Without one the whole circle is open once she is in the middle of it.
        let (cone, weight) = match (pushed, flowing) {
            (true, _) => (1.15, 5.0),
            (false, true) => (PI + 0.1, 1.1),
            (false, false) => (1.7, 1.65),
        };
        let best = |cone: f32, weight: f32, reach: f32| {
            let cost = |t: &Target| away(t).length() - t.radius + if self.flow.lying.contains(&t.id) { UPRIGHT } else { 0.0 } + weight * (1.0 - wish.dot(away(t).normalize_or_zero()));
            all.iter().filter(|t| level_with(p, t) && away(t).length() - t.radius < reach)
                .filter(|t| angle_diff(dir_yaw(wish), dir_yaw(away(t))).abs() < cone && visible(ph, p.chest(), t.pos))
                .min_by(|a, b| cost(a).total_cmp(&cost(b)).then(a.id.cmp(&b.id))).copied()
        };
        best(cone, weight, reach).or_else(|| best(1.7, 1.65, reach.min(STEP_IN)))
    }
}

impl Flow {
    /// Nothing is asked for any more.
    pub(super) fn unasked(&mut self) {
        self.buffer = 0.0;
        if let Some(m) = &mut self.now { m.queued = None }
    }
    /// The chain stays where it is.
    pub(super) fn hold(&mut self, dt: f32) {
        (self.idle, self.buffer) = ((self.idle - dt).max(0.0), 0.0);
    }
    /// The chain goes on from a blow or shortly after it.
    fn trail_for(&self, before: MoveState) -> Trail {
        if before == MoveState::Melee || before == MoveState::Ground && self.idle < PAUSE.end { self.trail } else { "" }
    }
}

/// Where she would strike: the way the player pushes, or else the way she faces. True if the player pushes.
pub(super) fn wish(i: &Input, p: &Player, cam: &Camera) -> (Vec3, bool) {
    let fwd = flat(cam.target - cam.eye).normalize_or(yaw_dir(p.yaw));
    let stick = fwd * i.mv.y + fwd.cross(Vec3::Y) * i.mv.x;
    if stick.length() > 0.3 { (stick.normalize(), true) } else { (yaw_dir(p.yaw), false) }
}

/// How much of the next `want` metres has a floor to land on, room for her body, and nothing that hurts. She never leaps over an edge.
pub(super) fn way_ahead(p: &Player, dir: Vec3, want: f32, perils: &[Peril], ph: &Physics) -> f32 {
    const PROBE: f32 = 0.22;
    /// Largest step up or down on the way.
    const STEP: f32 = 0.42;
    let mut y = p.pos.y;
    let mut free = 0.0;
    let count = (want / PROBE).ceil() as usize;
    for n in 1..=count {
        let s = (n as f32 * PROBE).min(want);
        let at = p.pos + dir * s;
        let Some(h) = ph.ray(at.with_y(y + 0.95), Vec3::NEG_Y, 0.95 + STEP) else { break };
        let in_peril = |q: &Peril| at.x > q.lo.x && at.x < q.hi.x && at.z > q.lo.z && at.z < q.hi.z && h.point.y > q.lo.y - 0.4 && h.point.y < q.hi.y + 0.2;
        if (h.point.y - y).abs() > STEP || h.normal.y < 0.6 || perils.iter().any(in_peril) { break }
        y = h.point.y;
        if !ph.capsule_free(at.with_y(y + 0.06), RADIUS * 0.8, CROUCH_HEIGHT + 0.45) { break }
        free = s;
    }
    free
}
